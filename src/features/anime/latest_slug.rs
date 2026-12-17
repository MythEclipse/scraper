use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use laravel::http::Json;
use laravel::routing::Params as Path;
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct LatestAnimeResponse {
    pub status: String,
    pub data: Vec<LatestAnimeItem>,
    pub pagination: Pagination,
}

#[utoipa::path(
    get,
    path = "/api/anime/latest/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Latest anime page"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn latest_slug(Path(slug): Path<String>) -> Result<Json<LatestAnimeResponse>, AppError> {
    info!("Starting request for latest slug: {}", slug);
    let (data, pagination) = wiring::use_cases().get_latest_anime_page(slug).await?;
    Ok(Json(LatestAnimeResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
