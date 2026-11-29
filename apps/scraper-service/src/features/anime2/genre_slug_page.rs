use crate::features::anime2::wiring;

use crate::core::api_response::ApiResponse;
use crate::core::app_error::AppError;
use crate::core::listing_card::GenreAnimeItem;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/genre/{slug}/{page}",
    tag = "anime2",
    operation_id = "anime2_genre_slug_page",
    responses(
        (status = 200, description = "Genre page with page", body = ApiResponse<Vec<GenreAnimeItem>>),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug, page = %page))]
pub async fn genre_slug_page(
    Path((slug, page)): Path<(String, u32)>,
) -> Result<Json<ApiResponse<Vec<GenreAnimeItem>>>, AppError> {
    info!(
        "Handling request for anime2 genre slug: {} page: {}",
        slug, page
    );
    let data = wiring::use_cases().genre_slug(slug, page).await?;
    Ok(Json(ApiResponse::success(
        data.into_iter().collect::<Vec<_>>(),
    )))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/anime2/genre/{slug}/{page}",
        genre_slug_page,
    )
}
crate::endpoint_plugin!("/api/anime2/genre/{slug}/{page}", genre_slug_page, register);
