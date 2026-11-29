//! Scraper service library root.
//!
//! Two directories, one rule:
//!
//! * [`core`] — feature-agnostic mechanism: HTTP, HTML parsing, retry, cache,
//!   pagination, errors, the endpoint registry. Nothing in here names a feature.
//! * [`features`] — one folder per feature. A folder owns its endpoints, wire
//!   model, caching policy, scraper and parser.
//!
//! Adding a feature is one new folder plus one line in [`features`]. No shared
//! file is edited, so features cannot break each other.

pub mod core;
pub mod features;

// ============================================================================
// Runtime — process wiring, configuration, telemetry
// ============================================================================
pub mod bootstrap;
pub mod config;
pub mod events;
pub mod observability;
