use crate::core::app_error::AppError;
use crate::features::komik::model_extra::ChapterResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/chapter/{slug} — Read a chapter.
#[utoipa::path(
    get,
    path = "/api/komik/chapter/{slug}",
    tag = "komik",
    operation_id = "komik_chapter_slug",
    responses(
        (status = 200, description = "Chapter data", body = ChapterResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn chapter_slug(Path(slug): Path<String>) -> Result<Json<ChapterResponse>, AppError> {
    info!("Handling request for komik chapter slug: {}", slug);
    let data = wiring::use_cases().chapter_slug(slug).await?;
    Ok(Json(ChapterResponse {
        message: "Ok".to_string(),
        data,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/komik/chapter/{slug}", chapter_slug)
}
crate::endpoint_plugin!("/api/komik/chapter/{slug}", chapter_slug, register);
