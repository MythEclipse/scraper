//! Axum handlers for search utilities.
//!
//! Ported from Shirokami-API `scraper/search/*.js`.
use tracing::instrument;

use axum::Json;
use axum::http::StatusCode;
use serde_json::Value;

use crate::core::app_error::AppError;

/// GET /search/bmkg
#[utoipa::path(
    get,
    path = "/search/bmkg",
    tag = "search",
    operation_id = "search_bmkg_handler",
    responses(
        (status = 200, description = "OK", body = serde_json::Value),
        (status = 400, description = "Bad Request"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all)]
pub async fn bmkg_handler() -> Result<(StatusCode, Json<Value>), AppError> {
    Ok((StatusCode::OK, Json(super::repository::fetch_bmkg().await?)))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/search/bmkg", axum::routing::get(bmkg_handler))
}
crate::endpoint_plugin!("/search/bmkg", bmkg_handler, register);
