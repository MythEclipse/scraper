use crate::features::anime2::wiring;

use crate::core::api_response::ApiResponse;
use crate::core::app_error::AppError;
use crate::core::listing_card::OngoingAnimeItemWithScore;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/ongoing_anime/{slug}",
    tag = "anime2",
    operation_id = "anime2_ongoing_anime_slug",
    responses(
        (status = 200, description = "Ongoing anime page", body = ApiResponse<Vec<OngoingAnimeItemWithScore>>),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn ongoing_anime_slug(
    Path(slug): Path<String>,
) -> Result<Json<ApiResponse<Vec<OngoingAnimeItemWithScore>>>, AppError> {
    let page = slug
        .parse::<u32>()
        .map_err(|_| AppError::ScraperError(format!("Invalid page number: {}", slug)))?;
    info!("Handling request for anime2 ongoing page: {}", page);
    let data = wiring::use_cases().ongoing_anime(page).await?;
    Ok(Json(ApiResponse::success(
        data.into_iter().collect::<Vec<_>>(),
    )))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/anime2/ongoing_anime/{slug}",
        ongoing_anime_slug,
    )
}
crate::endpoint_plugin!(
    "/api/anime2/ongoing_anime/{slug}",
    ongoing_anime_slug,
    register
);
