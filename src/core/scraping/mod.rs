//! Scraping mechanism shared by every feature.
//!
//! HTML fetching, parsing helpers, retry/backoff and rate limiting. A feature
//! brings its own selectors and its own parser; everything around that is here.

pub mod limiter;
pub mod parsing_utils;
pub mod pattern;
pub mod proxy_fetch;
pub mod retry;

/// Run a synchronous closure on the blocking pool, containing panics.
///
/// Mirrors the old `mytheclipse::compute` helper used by the gzip fallback.
pub fn compute<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + std::panic::UnwindSafe,
{
    std::panic::catch_unwind(f).map_err(|_| "compute task panicked".to_string())?
}
