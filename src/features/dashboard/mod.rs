//! Public service dashboard endpoint plugins.
//!
//! Four endpoints, one shared snapshot:
//!
//! * `GET /`           — server-rendered HTML page (see [`homepage`]).
//! * `GET /api/status` — the same snapshot as JSON (see [`status`]).
//! * `GET /favicon.svg`, `GET /favicon.ico` — the icon the page declares.
//!
//! The model and the OpenAPI-derived catalog live in [`snapshot`], the one
//! neutral support module both data endpoints share.
pub mod branding;
pub mod favicon_ico;
pub mod favicon_svg;
pub mod homepage;
pub mod snapshot;
pub mod status;
