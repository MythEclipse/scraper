//! Axum handlers for tool endpoints.
use tracing::instrument;

use axum::Json;
use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::Value;

use super::UrlParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// `GET /tool/tinyurl?url=https://example.com`
#[utoipa::path(
    get,
    path = "/tool/tinyurl",
    tag = "tool",
    operation_id = "tool_tinyurl",
    params(UrlParams),
    responses(
        (status = 200, description = "Shortened URL", body = Value),
        (status = 400, description = "Missing URL"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn tinyurl_handler(
    Query(params): Query<UrlParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let url = params
        .url
        .ok_or_else(|| AppError::BadRequest("url parameter is required".into()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_tinyurl(&url).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/tool/tinyurl", axum::routing::get(tinyurl_handler))
}
crate::endpoint_plugin!("/tool/tinyurl", tinyurl_handler, register);
