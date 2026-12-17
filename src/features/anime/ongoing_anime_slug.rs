use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use laravel::http::Json;
use laravel::routing::Params as Path;
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct OngoingAnimeResponse {
    pub status: String,
    pub data: Vec<OngoingAnimeListItem>,
    pub pagination: Pagination,
}

#[utoipa::path(
    get,
    path = "/api/anime/ongoing_anime/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Ongoing anime page"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn ongoing_anime_slug(
    Path(slug): Path<String>,
) -> Result<Json<OngoingAnimeResponse>, AppError> {
    info!("Starting request for ongoing_anime slug: {}", slug);
    let (data, pagination) = wiring::use_cases().get_ongoing_anime_page(slug).await?;
    Ok(Json(OngoingAnimeResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
