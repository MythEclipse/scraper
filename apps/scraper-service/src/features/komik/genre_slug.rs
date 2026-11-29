use crate::core::app_error::AppError;
use crate::features::komik::model_extra::GenreKomikResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/genre/{slug} — Genre-filtered komik list (first page).
#[utoipa::path(
    get,
    path = "/api/komik/genre/{slug}",
    tag = "komik",
    operation_id = "komik_genre_slug_index",
    responses(
        (status = 200, description = "Genre page", body = GenreKomikResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn genre_slug(Path(slug): Path<String>) -> Result<Json<GenreKomikResponse>, AppError> {
    info!("Handling request for komik genre slug: {}", slug);
    let slug_clone = slug.clone();
    let (data, pagination) = wiring::use_cases().genre_slug(slug).await?;
    Ok(Json(GenreKomikResponse {
        status: "Ok".to_string(),
        genre: slug_clone,
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/komik/genre/{slug}", genre_slug)
}
crate::endpoint_plugin!("/api/komik/genre/{slug}", genre_slug, register);
