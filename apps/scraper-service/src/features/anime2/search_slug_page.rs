use crate::features::anime2::wiring;

use crate::core::api_response::ApiResponse;
use crate::core::app_error::AppError;
use crate::core::listing_card::SearchAnimeItem;
use axum::{Json, extract::Path};
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/search/{slug}/{page}",
    tag = "anime2",
    operation_id = "anime2_search_slug_page",
    responses(
        (status = 200, description = "Search results with page", body = ApiResponse<Vec<SearchAnimeItem>>),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug, page = %page))]
pub async fn search_slug_page(
    Path((slug, page)): Path<(String, u32)>,
) -> Result<Json<ApiResponse<Vec<SearchAnimeItem>>>, AppError> {
    info!(
        "Handling request for anime2 search slug: {} page: {}",
        slug, page
    );
    let data = wiring::use_cases().search(slug, page).await?;
    Ok(Json(ApiResponse::success(
        data.into_iter().collect::<Vec<_>>(),
    )))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/anime2/search/{slug}/{page}",
        search_slug_page,
    )
}
crate::endpoint_plugin!(
    "/api/anime2/search/{slug}/{page}",
    search_slug_page,
    register
);
