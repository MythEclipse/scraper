//! Komiku base URLs.
//!
//! Two hosts are in play: the site (for the genre list, whose root returns the
//! `.bge` grid) and the API mirror (for `/manga/`, `/genre/<slug>/`,
//! `/search/<q>/`). Both are env-overridable at call time.

use std::env;

/// The site root.
pub fn base_url() -> String {
    env::var("KOMIK2_BASE_URL").unwrap_or_else(|_| "https://komiku.org".to_string())
}

/// The API mirror.
///
/// Its ROOT path returns an empty body, so the genre-list endpoint must fetch
/// from [`base_url`] instead of this root.
pub fn api_url() -> String {
    env::var("KOMIK2_API_URL").unwrap_or_else(|_| "https://api.komiku.org".to_string())
}
