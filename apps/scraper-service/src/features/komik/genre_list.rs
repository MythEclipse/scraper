use crate::core::app_error::AppError;
use crate::features::komik::model_extra::GenresResponse;
use crate::features::komik::wiring;
use axum::Json;
use tracing::{info, instrument};

/// GET /api/komik/genre_list — List all komik genres.
#[utoipa::path(
    get,
    path = "/api/komik/genre_list",
    tag = "komik",
    operation_id = "komik_genre_list",
    responses(
        (status = 200, description = "Genre list", body = GenresResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all)]
pub async fn genre_list() -> Result<Json<GenresResponse>, AppError> {
    info!("Handling request for komik genre list");
    let data = wiring::use_cases().genre_list().await?;
    Ok(Json(GenresResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/komik/genre_list", genre_list)
}
crate::endpoint_plugin!("/api/komik/genre_list", genre_list, register);
