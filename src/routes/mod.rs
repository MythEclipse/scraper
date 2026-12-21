//! Route files registered by the Laravel Rust application.

pub mod api;
pub mod catalog;
pub mod channels;
pub mod docs;
pub mod web;

pub use api::routes;
