use crate::features::anime2::wiring;

use crate::core::app_error::AppError;
use crate::features::anime2::model::GenresResponse;
use axum::Json;
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2/genre_list",
    tag = "anime2",
    operation_id = "anime2_genre_list",
    responses(
        (status = 200, description = "Genre list", body = GenresResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all)]
pub async fn genre_list() -> Result<Json<GenresResponse>, AppError> {
    info!("Handling request for anime2 genre list");
    let data = wiring::use_cases().genre_list().await?;
    Ok(Json(GenresResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
    }))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime2/genre_list", genre_list)
}
crate::endpoint_plugin!("/api/anime2/genre_list", genre_list, register);
