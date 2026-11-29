use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use axum::{Json, extract::Path};
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct ListResponse {
    pub message: String,
    pub data: Vec<CompleteAnimeListItem>,
    pub total: Option<i64>,
    pub pagination: Option<Pagination>,
}

#[utoipa::path(
    get,
    path = "/api/anime/complete_anime/{slug}",
    tag = "anime",
    responses(
        (status = 200, description = "Complete anime page"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn complete_anime_slug(Path(slug): Path<String>) -> Result<Json<ListResponse>, AppError> {
    info!("Starting request for complete_anime slug: {}", slug);
    let (data, pagination) = wiring::use_cases().get_complete_anime_page(slug).await?;
    let total = data.len() as i64;
    Ok(Json(ListResponse {
        message: "Success".to_string(),
        data: data.into_iter().collect(),
        total: Some(total),
        pagination: Some(pagination),
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/anime/complete_anime/{slug}",
        complete_anime_slug,
    )
}
crate::endpoint_plugin!(
    "/api/anime/complete_anime/{slug}",
    complete_anime_slug,
    register
);
