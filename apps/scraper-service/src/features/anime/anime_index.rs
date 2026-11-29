use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use axum::Json;
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime",
    tag = "anime",
    responses(
        (status = 200, description = "Anime index", body = AnimeData),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all)]
pub async fn anime_index() -> Result<Json<AnimeData>, AppError> {
    info!("Handling request for anime index");
    let data = wiring::use_cases().get_anime_index().await?;
    Ok(Json(data))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime", anime_index)
}
crate::endpoint_plugin!("/api/anime", anime_index, register);
