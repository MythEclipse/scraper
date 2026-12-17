use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use laravel::http::Json;
use laravel::routing::Params as Path;
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct DetailResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    pub data: AnimeDetailData,
}

#[utoipa::path(
    get,
    path = "/api/anime/detail/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Anime detail"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn detail_slug(Path(slug): Path<String>) -> Result<Json<DetailResponse>, AppError> {
    info!("Starting request for detail slug: {}", slug);
    let data = wiring::use_cases().get_anime_detail(slug).await?;
    Ok(Json(DetailResponse {
        status: Some("Ok".to_string()),
        data,
    }))
}
