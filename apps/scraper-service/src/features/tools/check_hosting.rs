//! Axum handlers for tool endpoints.
use tracing::instrument;

use axum::Json;
use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::Value;

use super::DomainParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// GET /tool/check-hosting?domain=example.com
#[utoipa::path(
    get,
    path = "/tool/check-hosting",
    tag = "tool",
    operation_id = "tool_check_hosting",
    params(DomainParams),
    responses(
        (status = 200, description = "Hosting info", body = Value),
        (status = 400, description = "Missing domain"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn check_hosting_handler(
    Query(params): Query<DomainParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let domain = params
        .domain
        .ok_or_else(|| AppError::BadRequest("domain parameter is required".into()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_check_hosting(&domain).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route(
        "/tool/check-hosting",
        axum::routing::get(check_hosting_handler),
    )
}
crate::endpoint_plugin!("/tool/check-hosting", check_hosting_handler, register);
