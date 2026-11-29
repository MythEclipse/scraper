use crate::features::anime2::wiring;

use crate::core::api_response::ApiResponse;
use crate::core::app_error::AppError;
use crate::core::listing_card::GenreAnimeItem;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/genre/{slug}",
    tag = "anime2",
    operation_id = "anime2_genre_slug_index",
    responses(
        (status = 200, description = "Genre page", body = ApiResponse<Vec<GenreAnimeItem>>),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn genre_slug_index(
    Path(slug): Path<String>,
) -> Result<Json<ApiResponse<Vec<GenreAnimeItem>>>, AppError> {
    info!("Handling request for anime2 genre slug: {}", slug);
    let data = wiring::use_cases().genre_slug(slug, 1).await?;
    Ok(Json(ApiResponse::success(
        data.into_iter().collect::<Vec<_>>(),
    )))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime2/genre/{slug}", genre_slug_index)
}
crate::endpoint_plugin!("/api/anime2/genre/{slug}", genre_slug_index, register);
