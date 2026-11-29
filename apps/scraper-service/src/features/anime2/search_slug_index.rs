use crate::features::anime2::wiring;

use crate::core::api_response::ApiResponse;
use crate::core::app_error::AppError;
use crate::core::listing_card::SearchAnimeItem;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/search/{slug}",
    tag = "anime2",
    operation_id = "anime2_search_slug_index",
    responses(
        (status = 200, description = "Search results", body = ApiResponse<Vec<SearchAnimeItem>>),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn search_slug_index(
    Path(slug): Path<String>,
) -> Result<Json<ApiResponse<Vec<SearchAnimeItem>>>, AppError> {
    info!("Handling request for anime2 search slug: {}", slug);
    let data = wiring::use_cases().search(slug, 1).await?;
    Ok(Json(ApiResponse::success(
        data.into_iter().collect::<Vec<_>>(),
    )))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime2/search/{slug}", search_slug_index)
}
crate::endpoint_plugin!("/api/anime2/search/{slug}", search_slug_index, register);
