//! Axum handlers for search utilities.
//!
//! Ported from Shirokami-API `scraper/search/*.js`.
use tracing::instrument;

use axum::Json;
use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::Value;

use super::SearchParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// GET /search/yt?query=rickroll
fn require(value: Option<&String>, name: &str) -> Result<String, AppError> {
    value
        .cloned()
        .ok_or_else(|| AppError::BadRequest(format!("Missing '{}' parameter", name)))
}

#[utoipa::path(
    get,
    path = "/search/yt",
    tag = "search",
    operation_id = "search_yt_handler",
    params(super::SearchParams),
    responses(
        (status = 200, description = "OK", body = serde_json::Value),
        (status = 400, description = "Bad Request"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(p = ?p))]
pub async fn yt_handler(
    Query(p): Query<SearchParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let p = validate(p)?;
    let query = require(p.query.as_ref().or(p.q.as_ref()), "query")?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_yt_search(&query).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/search/yt", axum::routing::get(yt_handler))
}
crate::endpoint_plugin!("/search/yt", yt_handler, register);
