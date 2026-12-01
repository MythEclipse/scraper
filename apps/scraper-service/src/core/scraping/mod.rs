//! Scraping mechanism shared by every feature.
//!
//! HTML fetching, parsing helpers, retry/backoff and rate limiting. A feature
//! brings its own selectors and its own parser; everything around that is here.

pub mod limiter;
pub mod parsing_utils;
pub mod pattern;
pub mod proxy_fetch;
pub mod retry;
