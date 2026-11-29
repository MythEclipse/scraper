//! Axum handlers for tool endpoints.
use tracing::instrument;

use axum::Json;
use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::Value;

use super::DomainParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// GET /tool/whois?domain=example.com
#[utoipa::path(
    get,
    path = "/tool/whois",
    tag = "tool",
    operation_id = "tool_whois",
    params(DomainParams),
    responses(
        (status = 200, description = "WHOIS info", body = Value),
        (status = 400, description = "Missing domain"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn whois_handler(
    Query(params): Query<DomainParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let domain = params
        .domain
        .ok_or_else(|| AppError::BadRequest("domain parameter is required".into()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_whois(&domain).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/tool/whois", axum::routing::get(whois_handler))
}
crate::endpoint_plugin!("/tool/whois", whois_handler, register);
