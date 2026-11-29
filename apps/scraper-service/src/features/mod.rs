//! One folder per feature.
//!
//! Every feature owns its endpoints, wire model, caching policy, scraper and
//! parser. Adding a feature is a new folder plus one `pub mod` line here; no
//! other file in the tree changes, so a new feature cannot disturb an existing
//! one.
//!
//! Each feature module exports the same three things, and only those:
//!
//! * its endpoint files, which self-register through
//!   [`crate::core::plugin::endpoint_plugin`];
//! * `model` — the response shapes it serialises;
//! * `wiring` — the one function that returns its use cases.

pub mod anime;
pub mod anime2;
pub mod dashboard;
pub mod download;
pub mod health;
pub mod image;
pub mod komik;
pub mod misc;
pub mod search;
pub mod stalk;
pub mod tools;
