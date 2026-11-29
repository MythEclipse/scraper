use crate::core::app_error::AppError;
use crate::features::komik::model_extra::DetailResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/detail/{slug} — Komik detail by slug.
#[utoipa::path(
    get,
    path = "/api/komik/detail/{slug}",
    tag = "komik",
    operation_id = "komik_detail_slug",
    responses(
        (status = 200, description = "Komik detail", body = DetailResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn detail_slug(Path(slug): Path<String>) -> Result<Json<DetailResponse>, AppError> {
    info!("Handling request for komik detail slug: {}", slug);
    let data = wiring::use_cases().detail_slug(slug).await?;
    Ok(Json(DetailResponse { status: true, data }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/komik/detail/{slug}", detail_slug)
}
crate::endpoint_plugin!("/api/komik/detail/{slug}", detail_slug, register);
