//! Miscellaneous data endpoints.
use crate::core::app_error::AppError;
use axum::{Json, http::StatusCode};
use serde_json::Value;
use tracing::instrument;
/// GET /misc/harga-emas
#[utoipa::path(
    get,
    path = "/misc/harga-emas",
    tag = "misc",
    operation_id = "harga_emas",
    responses(
        (status = 200, description = "Gold prices (Antam)", body = Value),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all)]
pub async fn harga_emas_handler() -> Result<(StatusCode, Json<Value>), AppError> {
    let result = super::repository::fetch_harga_emas().await?;
    Ok((StatusCode::OK, Json(result)))
}
