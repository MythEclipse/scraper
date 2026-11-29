use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use axum::{Json, extract::Path};
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct SearchResponse {
    pub status: String,
    pub data: Vec<SearchAnimeItem>,
    pub pagination: Pagination,
}

#[utoipa::path(
    get,
    path = "/api/anime/search/{slug}/{page}",
    tag = "anime",
    responses(
        (status = 200, description = "Search results with page"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug, page = %page))]
pub async fn search_slug_page(
    Path((slug, page)): Path<(String, String)>,
) -> Result<Json<SearchResponse>, AppError> {
    info!("Starting request for search slug: {} page: {}", slug, page);
    let (data, pagination) = wiring::use_cases()
        .get_search_anime_page(slug, page)
        .await?;
    Ok(Json(SearchResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/anime/search/{slug}/{page}",
        search_slug_page,
    )
}
crate::endpoint_plugin!(
    "/api/anime/search/{slug}/{page}",
    search_slug_page,
    register
);
