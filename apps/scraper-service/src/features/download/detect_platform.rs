use super::types::DownloadParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;
use crate::features::download::wiring as use_cases;
use axum::{Json, extract::Query};
use serde_json::Value;
use tracing::instrument;

#[utoipa::path(
    get,
    path = "/download/detect",
    tag = "download",
    params(DownloadParams),
    responses((status = 200, description = "Detected platform"))
)]
#[instrument(skip_all)]
pub async fn handler(Query(params): Query<DownloadParams>) -> Result<Json<Value>, AppError> {
    let params = validate(params)?;
    let platform = use_cases::detect_platform(&params.url);
    Ok(Json(serde_json::json!({
        "platform": platform,
        "url": params.url,
    })))
}

fn register(r: axum::Router) -> axum::Router {
    r.route("/download/detect", axum::routing::get(handler))
}
crate::endpoint_plugin!("/download/detect", handler, register);
