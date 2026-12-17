use crate::core::app_error::AppError;
use crate::features::komik::model_extra::GenreKomikResponse;
use crate::features::komik::wiring;
use axum::Json;
use laravel::routing::Params as Path;
use tracing::{info, instrument};

/// GET /api/komik/manhua/{slug} — Manhua list (slug is the page number).
#[utoipa::path(
    get,
    path = "/api/komik/manhua/{slug}",
    tag = "komik",
    operation_id = "komik_manhua_slug",
    responses(
        (status = 200, description = "Manhua list", body = GenreKomikResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn manhua_slug(Path(slug): Path<String>) -> Result<Json<GenreKomikResponse>, AppError> {
    let page = slug
        .parse::<u32>()
        .map_err(|_| AppError::ScraperError("Invalid page number".to_string()))?;
    info!("Handling request for komik manhua page: {}", page);
    let (data, pagination) = wiring::use_cases().manhua_slug(page.to_string()).await?;
    Ok(Json(GenreKomikResponse {
        status: "Ok".to_string(),
        genre: "manhua".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
