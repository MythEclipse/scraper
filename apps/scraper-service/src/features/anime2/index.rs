use crate::features::anime2::wiring;

use crate::core::app_error::AppError;
use crate::features::anime2::model::Anime2Response;
use axum::Json;
use tracing::{info, instrument};

#[utoipa::path(
    get,
    path = "/api/anime2",
    tag = "anime2",
    operation_id = "anime2_index",
    responses(
        (status = 200, description = "Anime2 index", body = Anime2Response),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all)]
pub async fn index() -> Result<Json<Anime2Response>, AppError> {
    info!("Handling request for anime2 index");
    let data = wiring::use_cases().index().await?;
    Ok(Json(Anime2Response {
        status: "Ok".to_string(),
        data,
    }))
}

fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/anime2", index)
}
crate::endpoint_plugin!("/api/anime2", index, register);
