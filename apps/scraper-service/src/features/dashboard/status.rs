//! Dashboard status endpoint.
//!
//! `GET /api/status` — the live snapshot as JSON.
//!
//! Public on purpose: an external uptime checker should be able to read the
//! same numbers the page shows without scraping HTML.

use axum::Json;
use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::snapshot;

#[utoipa::path(get, path = "/api/status", tag = "service", operation_id = "status_json", responses((status = 200, description = "Live service status")))]
pub async fn handler() -> Response {
    let mut response = Json(snapshot::snapshot()).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

pub(super) fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/status", handler)
}
crate::endpoint_plugin!("/api/status", handler, register);
