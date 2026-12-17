//! Feature-agnostic mechanism.
//!
//! Nothing in this module names a feature. It provides the pieces every feature
//! needs — errors, HTTP, HTML parsing, retry, cache, pagination, request
//! validation — so a feature can be added without editing anything here.

pub mod api_response;
pub mod app_error;
pub mod cache;
pub mod cache_ttl;
pub mod error;
pub mod http;
pub mod http_client;
pub mod listing_card;
pub mod pagination;
pub mod redis_backend;
pub mod redis_cache;
pub mod redis_connection;
pub mod scraping;
pub mod text;
pub mod validation;
