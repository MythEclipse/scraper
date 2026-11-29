//! Dashboard icon endpoint.
//!
//! `GET /favicon.ico` — what a browser asks for unprompted.
//!
//! Serving the SVG here keeps the access log free of a 404 on every first visit;
//! browsers that ignore the type sniff the SVG fine, and the `<link>` tags in
//! the page already name the SVG explicitly for the ones that do not.

use axum::response::{IntoResponse, Response};

use super::favicon_svg;

#[utoipa::path(get, path = "/favicon.ico", tag = "service", operation_id = "favicon_ico", responses((status = 200, description = "Dashboard icon")))]
pub async fn handler() -> Response {
    favicon_svg::handler().await.into_response()
}

pub(super) fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/favicon.ico", handler)
}
crate::endpoint_plugin!("/favicon.ico", handler, register);
