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

/// GET /search/google?query=rust
fn require(value: Option<&String>, name: &str) -> Result<String, AppError> {
    value
        .cloned()
        .ok_or_else(|| AppError::BadRequest(format!("Missing '{}' parameter", name)))
}

#[utoipa::path(
    get,
    path = "/search/google",
    tag = "search",
    operation_id = "search_google_handler",
    params(super::SearchParams),
    responses(
        (status = 200, description = "OK", body = serde_json::Value),
        (status = 400, description = "Bad Request"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(p = ?p))]
pub async fn google_handler(
    Query(p): Query<SearchParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let p = validate(p)?;
    let query = require(p.query.as_ref().or(p.q.as_ref()), "query")?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_google(&query).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/search/google", axum::routing::get(google_handler))
}
crate::endpoint_plugin!("/search/google", google_handler, register);
