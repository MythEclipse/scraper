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
    path = "/api/anime/search/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Search results"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn search_slug_index(Path(slug): Path<String>) -> Result<Json<SearchResponse>, AppError> {
    info!("Starting request for search slug: {}", slug);
    let (data, pagination) = wiring::use_cases()
        .get_search_anime_page(slug, "1".to_string())
        .await?;
    Ok(Json(SearchResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime/search/{slug}", search_slug_index)
}
crate::endpoint_plugin!("/api/anime/search/{slug}", search_slug_index, register);
