//! Dashboard SVG favicon endpoint.
//!
//! `GET /favicon.svg` — the icon the page declares.

use laravel::http::{IntoResponse, Response, header};

/// The pixelated `S` cyber-tile emblem, matching the header lockup and PNG icons.
pub const FAVICON_SVG: &str = include_str!("assets/logo-pixel.svg");

#[utoipa::path(get, path = "/favicon.svg", tag = "service", operation_id = "favicon_svg", responses((status = 200, description = "Dashboard SVG favicon")))]
pub async fn handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        FAVICON_SVG,
    )
        .into_response()
}
