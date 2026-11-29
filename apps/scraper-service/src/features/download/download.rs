use super::types::DownloadParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;
use crate::features::download::model_extra::DownloadResponse;
use crate::features::download::wiring as use_cases;
use axum::{Json, extract::Query};
use tracing::instrument;

/// `/download?url=...`
#[utoipa::path(
    get,
    path = "/download",
    tag = "download",
    operation_id = "dl_download",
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
    let merge = params
        .merge
        .as_deref()
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let result = if merge {
        // All-in-one with merge=true → force merge for YouTube URLs.
        if use_cases::detect_platform(&params.url) == "youtube" {
            use_cases::use_cases()
                .download_youtube_merge(&params.url, params.quality.as_deref().unwrap_or("720"))
                .await?
        } else {
            use_cases::use_cases()
                .download_all_in_one(&params.url, params.cookies.as_deref())
                .await?
        }
    } else {
        use_cases::use_cases()
            .download_all_in_one(&params.url, params.cookies.as_deref())
            .await?
    };
    Ok(Json(DownloadResponse::ok(result)))
}

fn register(r: axum::Router) -> axum::Router {
    r.route("/download", axum::routing::get(handler))
}
crate::endpoint_plugin!("/download", handler, register);
