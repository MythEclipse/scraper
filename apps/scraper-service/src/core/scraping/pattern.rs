//! Fallible, compiled-once patterns shared by parsers and downloaders.

use std::sync::OnceLock;

use regex::Regex;
use scraper::Selector;

use crate::core::error::ScrapingError;

/// Pattern types compile with static dispatch; callers borrow the cached value.
pub trait Pattern: Sized {
    fn compile(source: &str) -> Result<Self, String>;
}

impl Pattern for Regex {
    fn compile(source: &str) -> Result<Self, String> {
        Regex::new(source).map_err(|error| format!("invalid regex {source:?}: {error}"))
    }
}

impl Pattern for Selector {
    fn compile(source: &str) -> Result<Self, String> {
        Selector::parse(source)
            .map_err(|error| format!("invalid CSS selector {source:?}: {error:?}"))
    }
}

pub struct CachedPattern<T> {
    source: &'static str,
    compiled: OnceLock<Result<T, String>>,
}

impl<T: Pattern> CachedPattern<T> {
    pub const fn new(source: &'static str) -> Self {
        Self {
            source,
            compiled: OnceLock::new(),
        }
    }

    pub fn get(&self) -> Result<&T, ScrapingError> {
        self.compiled
            .get_or_init(|| T::compile(self.source))
            .as_ref()
            .map_err(|error| ScrapingError::Parse(error.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_values_are_reused() -> Result<(), ScrapingError> {
        let pattern = CachedPattern::<Regex>::new(r"chapter-(\d+)");
        assert!(pattern.get()?.is_match("chapter-42"));
        assert!(std::ptr::eq(pattern.get()?, pattern.get()?));
        let selector = CachedPattern::<Selector>::new("article a[href]");
        assert!(std::ptr::eq(selector.get()?, selector.get()?));
        Ok(())
    }

    #[test]
    fn invalid_patterns_return_parse_errors() {
        let regex = CachedPattern::<Regex>::new("(");
        let selector = CachedPattern::<Selector>::new("[");
        assert!(matches!(regex.get(), Err(ScrapingError::Parse(_))));
        assert!(matches!(selector.get(), Err(ScrapingError::Parse(_))));
        assert!(regex.get().is_err(), "cached failures remain errors");
    }
}
