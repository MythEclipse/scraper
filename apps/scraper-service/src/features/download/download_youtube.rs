use super::types::DownloadParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;
use crate::features::download::model_extra::DownloadResponse;
use crate::features::download::wiring as use_cases;
use axum::{Json, extract::Query};
use tracing::instrument;

/// `/download/youtube?url=...`
#[utoipa::path(
    get,
    path = "/download/youtube",
    tag = "download",
    operation_id = "dl_download_youtube",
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
    let quality = params.quality.as_deref().unwrap_or("720");
    let merge = params
        .merge
        .as_deref()
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let result = if merge {
        use_cases::use_cases()
            .download_youtube_merge(&params.url, quality)
            .await?
    } else {
        use_cases::use_cases()
            .download_youtube(&params.url, quality)
            .await?
    };
    Ok(Json(DownloadResponse::ok(result)))
}

fn register(r: axum::Router) -> axum::Router {
    r.route("/download/youtube", axum::routing::get(handler))
}
crate::endpoint_plugin!("/download/youtube", handler, register);
