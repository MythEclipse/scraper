//! The anime feature's single entry point for endpoints.
//!
//! Endpoints call `use_cases()` and nothing else, so the concrete repository and
//! cache are named in exactly one place.

pub use super::use_cases::{AnimeUseCases, use_cases};
