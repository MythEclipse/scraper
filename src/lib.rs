//! Scraper service library root (Laravel for Rust).
//!
//! * [`core`] — feature-agnostic mechanism: HTTP, HTML parsing, retry, cache,
//!   pagination, errors.
//! * [`features`] — one folder per feature. A folder owns its endpoints, wire
//!   model, caching policy, scraper and parser.
//! * [`app`] / [`routes`] — Laravel Rust application wiring and route tables.

pub mod app;
pub mod config;
pub mod core;
pub mod features;
pub mod http;
pub mod models;
pub mod observability;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
