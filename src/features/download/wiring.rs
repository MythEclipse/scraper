//! The download feature's single entry point for endpoints.
//!
//! Endpoints call `use_cases()` for extraction and `detect_platform()` for URL
//! classification; both are named here and nowhere else.

pub use super::use_cases::{DownloaderUseCases, detect_platform, use_cases};
