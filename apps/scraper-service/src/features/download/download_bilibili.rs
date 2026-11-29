use super::types::DownloadParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;
use crate::features::download::model_extra::DownloadResponse;
use crate::features::download::wiring as use_cases;
use axum::{Json, extract::Query};
use tracing::instrument;

/// `/download/bilibili?url=...`
#[utoipa::path(
    get,
    path = "/download/bilibili",
    tag = "download",
    operation_id = "dl_download_bilibili",
    params(DownloadParams),
    responses(
        (status = 200, description = "Download result", body = DownloadResponse),
        (status = 400, description = "Bad URL or platform"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all)]
pub async fn handler(
    Query(params): Query<DownloadParams>,
) -> Result<Json<DownloadResponse>, AppError> {
    let params = validate(params)?;
    let result = use_cases::use_cases()
        .download_bilibili(&params.url)
        .await?;
    Ok(Json(DownloadResponse::ok(result)))
}

// ========================================================================
// Merged-file static serving
// ========================================================================

fn register(r: axum::Router) -> axum::Router {
    r.route("/download/bilibili", axum::routing::get(handler))
}
crate::endpoint_plugin!("/download/bilibili", handler, register);
