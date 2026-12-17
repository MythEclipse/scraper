use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use laravel::http::Json;
use laravel::routing::Params as Path;
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct FullResponse {
    pub status: String,
    pub data: AnimeFullData,
}

#[utoipa::path(
    get,
    path = "/api/anime/full/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Full episode details"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn full_slug(Path(slug): Path<String>) -> Result<Json<FullResponse>, AppError> {
    info!("Starting request for full slug: {}", slug);
    let data = wiring::use_cases().get_anime_full(slug).await?;
    Ok(Json(FullResponse {
        status: "Ok".to_string(),
        data,
    }))
}
