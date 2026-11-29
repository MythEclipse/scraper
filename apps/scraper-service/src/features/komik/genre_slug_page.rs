use crate::core::app_error::AppError;
use crate::features::komik::model_extra::GenreKomikResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/genre/{slug}/{page} — Paginated genre results.
#[utoipa::path(
    get,
    path = "/api/komik/genre/{slug}/{page}",
    tag = "komik",
    operation_id = "komik_genre_slug_page",
    responses(
        (status = 200, description = "Genre page with page", body = GenreKomikResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug, page = %page))]
pub async fn genre_slug_page(
    Path((slug, page)): Path<(String, String)>,
) -> Result<Json<GenreKomikResponse>, AppError> {
    let page_num = page
        .parse::<u32>()
        .map_err(|_| AppError::ScraperError("Invalid page number".to_string()))?;
    info!(
        "Handling request for komik genre slug: {} page: {}",
        slug, page_num
    );
    let (data, pagination) = wiring::use_cases()
        .genre_slug_page(slug.clone(), page_num)
        .await?;
    Ok(Json(GenreKomikResponse {
        status: "Ok".to_string(),
        genre: slug,
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/komik/genre/{slug}/{page}",
        genre_slug_page,
    )
}
crate::endpoint_plugin!("/api/komik/genre/{slug}/{page}", genre_slug_page, register);
