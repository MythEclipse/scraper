use crate::core::app_error::AppError;
use crate::features::komik::model_extra::GenreKomikResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/manhwa/{slug} — Manhwa list (slug is the page number).
#[utoipa::path(
    get,
    path = "/api/komik/manhwa/{slug}",
    tag = "komik",
    operation_id = "komik_manhwa_slug",
    responses(
        (status = 200, description = "Manhwa list", body = GenreKomikResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn manhwa_slug(Path(slug): Path<String>) -> Result<Json<GenreKomikResponse>, AppError> {
    let page = slug
        .parse::<u32>()
        .map_err(|_| AppError::ScraperError("Invalid page number".to_string()))?;
    info!("Handling request for komik manhwa page: {}", page);
    let (data, pagination) = wiring::use_cases().manhwa_slug(page.to_string()).await?;
    Ok(Json(GenreKomikResponse {
        status: "Ok".to_string(),
        genre: "manhwa".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/komik/manhwa/{slug}", manhwa_slug)
}
crate::endpoint_plugin!("/api/komik/manhwa/{slug}", manhwa_slug, register);
