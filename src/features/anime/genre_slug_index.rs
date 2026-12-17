use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use laravel::http::Json;
use laravel::routing::Params as Path;
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct GenreListResponse {
    pub status: String,
    pub data: Vec<GenreAnimeItem>,
    pub pagination: Pagination,
}

#[utoipa::path(
    get,
    path = "/api/anime/genre/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Genre page"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn genre_slug_index(
    Path(slug): Path<String>,
) -> Result<Json<GenreListResponse>, AppError> {
    info!("Starting request for genre slug: {}", slug);
    let (data, pagination) = wiring::use_cases()
        .get_genre_anime_page(slug, "1".to_string())
        .await?;
    Ok(Json(GenreListResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
