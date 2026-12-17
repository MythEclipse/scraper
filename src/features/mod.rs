//! One folder per feature.
//!
//! Every feature owns its endpoints, wire model, caching policy, scraper and
//! parser. Routes are declared explicitly in [`crate::routes::api`]; each
//! feature module exports its endpoint files, `model` — the response shapes it
//! serialises — and `wiring` — the one function that returns its use cases.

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
