//! Otakudesu base URL.
//!
//! Read from the environment at call time so a deployment can repoint the source
//! without a rebuild, and normalised without a trailing slash so every call site
//! can append `/{path}` without emitting a double slash (the site 301s those
//! away, costing a round trip per scrape).

use std::env;

/// Canonical base, stored without a trailing slash.
pub const OTAKUDESU_BASE_URL: &str = "https://otakudesu.blog";

/// The configured base URL, without a trailing slash.
pub fn base_url() -> String {
    let base = env::var("OTAKUDESU_BASE_URL").unwrap_or_else(|_| OTAKUDESU_BASE_URL.to_string());
    base.trim_end_matches('/').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_the_blog_domain() {
        assert_eq!(OTAKUDESU_BASE_URL, "https://otakudesu.blog");
    }

    #[test]
    fn normalization_strips_trailing_slashes() {
        assert_eq!(base_url().trim_end_matches('/'), OTAKUDESU_BASE_URL);
    }
}
