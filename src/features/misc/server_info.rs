//! Miscellaneous data endpoints.
use crate::core::app_error::AppError;
use axum::{Json, http::StatusCode};
use serde_json::Value;
use tracing::instrument;
/// GET /misc/server-info
#[utoipa::path(
    get,
    path = "/misc/server-info",
    tag = "misc",
    operation_id = "server_info",
    responses(
        (status = 200, description = "Server info", body = Value),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all)]
pub async fn server_info_handler() -> Result<(StatusCode, Json<Value>), AppError> {
    let result = super::repository::fetch_server_info().await?;
    Ok((StatusCode::OK, Json(result)))
}
