use crate::features::anime2::wiring;

use crate::core::api_response::ApiResponse;
use crate::core::app_error::AppError;
use crate::core::listing_card::LatestAnimeItem;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/latest/{slug}",
    tag = "anime2",
    operation_id = "anime2_latest_slug",
    responses(
        (status = 200, description = "Latest anime page", body = ApiResponse<Vec<LatestAnimeItem>>),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn latest_slug(
    Path(slug): Path<String>,
) -> Result<Json<ApiResponse<Vec<LatestAnimeItem>>>, AppError> {
    let page = slug
        .parse::<u32>()
        .map_err(|_| AppError::ScraperError(format!("Invalid page number: {}", slug)))?;
    info!("Handling request for anime2 latest page: {}", page);
    let data = wiring::use_cases().latest(page).await?;
    Ok(Json(ApiResponse::success(
        data.into_iter().collect::<Vec<_>>(),
    )))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime2/latest/{slug}", latest_slug)
}
crate::endpoint_plugin!("/api/anime2/latest/{slug}", latest_slug, register);
