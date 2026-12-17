//! Dashboard SVG favicon endpoint.
//!
//! `GET /favicon.svg` — the icon the page declares.

use laravel::http::{IntoResponse, Response, header};

/// The same `S` mark the page header draws, as an SVG.
const FAVICON_SVG: &str = concat!(
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">"##,
    r##"<rect width="64" height="64" rx="16" fill="#4f9cf9"/>"##,
    r##"<text x="32" y="45" font-family="system-ui,sans-serif" font-size="40" "##,
    r##"font-weight="800" fill="#ffffff" text-anchor="middle">S</text></svg>"##,
);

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
