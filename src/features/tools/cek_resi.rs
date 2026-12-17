//! Axum handlers for tool endpoints.
use tracing::instrument;

use axum::Json;
use axum::http::StatusCode;
use laravel::http::Query;
use serde_json::Value;

use super::ResiParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// GET /tool/cek-resi?resi=...&ekspedisi=...
#[utoipa::path(
    get,
    path = "/tool/cek-resi",
    tag = "tool",
    operation_id = "tool_cek_resi",
    params(ResiParams),
    responses(
        (status = 200, description = "Shipment tracking", body = Value),
        (status = 400, description = "Missing resi"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn cek_resi_handler(
    Query(params): Query<ResiParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let ResiParams { resi, ekspedisi } = params;
    let resi = resi.ok_or_else(|| AppError::BadRequest("resi parameter is required".into()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_cek_resi(&resi, ekspedisi.as_deref()).await?),
    ))
}
