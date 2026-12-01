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

/// GET /search/jadwal-sholat?kota=jakarta
fn require(value: Option<&String>, name: &str) -> Result<String, AppError> {
    value
        .cloned()
        .ok_or_else(|| AppError::BadRequest(format!("Missing '{}' parameter", name)))
}

#[utoipa::path(
    get,
    path = "/search/jadwal-sholat",
    tag = "search",
    operation_id = "search_jadwal_sholat_handler",
    params(super::SearchParams),
    responses(
        (status = 200, description = "OK", body = serde_json::Value),
        (status = 400, description = "Bad Request"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(p = ?p))]
pub async fn jadwal_sholat_handler(
    Query(p): Query<SearchParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let p = validate(p)?;
    let kota = require(p.kota.as_ref(), "kota")?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_jadwal_sholat(&kota).await?),
    ))
}
fn register(r: axum::Router) -> axum::Router {
    r.route(
        "/search/jadwal-sholat",
        axum::routing::get(jadwal_sholat_handler),
    )
}
crate::endpoint_plugin!("/search/jadwal-sholat", jadwal_sholat_handler, register);
