//! Axum handlers for tool endpoints.
use tracing::instrument;

use axum::Json;
use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::Value;

use super::IpParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// GET /tool/iplocation?ip=1.1.1.1
#[utoipa::path(
    get,
    path = "/tool/iplocation",
    tag = "tool",
    operation_id = "tool_ip_location",
    params(IpParams),
    responses(
        (status = 200, description = "IP geolocation", body = Value),
        (status = 400, description = "Missing IP"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn ip_location_handler(
    Query(params): Query<IpParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let ip = params
        .ip
        .ok_or_else(|| AppError::BadRequest("ip parameter is required".into()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_ip_location(&ip).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/tool/iplocation", axum::routing::get(ip_location_handler))
}
crate::endpoint_plugin!("/tool/iplocation", ip_location_handler, register);
