//! Axum handlers for tool endpoints.
use tracing::instrument;

use axum::Json;
use axum::http::StatusCode;
use serde_json::Value;

use crate::core::app_error::AppError;

/// GET /tool/hargapangan
#[utoipa::path(
    get,
    path = "/tool/hargapangan",
    tag = "tool",
    operation_id = "tool_hargapangan",
    responses(
        (status = 200, description = "Food prices", body = Value),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all)]
pub async fn hargapangan_handler() -> Result<(StatusCode, Json<Value>), AppError> {
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_hargapangan().await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/tool/hargapangan", axum::routing::get(hargapangan_handler))
}
crate::endpoint_plugin!("/tool/hargapangan", hargapangan_handler, register);
