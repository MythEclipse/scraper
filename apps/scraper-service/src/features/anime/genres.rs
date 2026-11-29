use crate::core::app_error::AppError;
use crate::features::anime::model::*;
use crate::features::anime::wiring;
use axum::Json;
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct GenresResponse {
    pub status: String,
    pub data: Vec<Genre>,
}

#[utoipa::path(
    get,
    path = "/api/anime/genre_list",
    tag = "anime",
    responses(
        (status = 200, description = "Genre list"),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all)]
pub async fn genres() -> Result<Json<GenresResponse>, AppError> {
    info!("Handling request for anime genres");
    let data = wiring::use_cases().get_genres().await?;
    Ok(Json(GenresResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime/genre_list", genres)
}
crate::endpoint_plugin!("/api/anime/genre_list", genres, register);
