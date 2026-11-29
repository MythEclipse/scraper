use crate::features::anime2::wiring;

use crate::core::app_error::AppError;
use crate::features::anime2::model::DetailResponse;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/detail/{slug}",
    tag = "anime2",
    operation_id = "anime2_detail_slug",
    responses(
        (status = 200, description = "Anime detail", body = DetailResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn detail_slug(Path(slug): Path<String>) -> Result<Json<DetailResponse>, AppError> {
    info!("Handling request for anime2 detail slug: {}", slug);
    let data = wiring::use_cases().detail(slug).await?;
    Ok(Json(DetailResponse {
        status: "Ok".to_string(),
        data,
    }))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime2/detail/{slug}", detail_slug)
}
crate::endpoint_plugin!("/api/anime2/detail/{slug}", detail_slug, register);
