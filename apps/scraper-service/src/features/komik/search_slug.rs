use crate::core::app_error::AppError;
use crate::features::komik::model_extra::SearchKomikResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/search/{slug} — Search komik (first page).
#[utoipa::path(
    get,
    path = "/api/komik/search/{slug}",
    tag = "komik",
    operation_id = "komik_search_slug_index",
    responses(
        (status = 200, description = "Search results", body = SearchKomikResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug))]
pub async fn search_slug(Path(slug): Path<String>) -> Result<Json<SearchKomikResponse>, AppError> {
    info!("Handling request for komik search slug: {}", slug);
    let (data, pagination) = wiring::use_cases().search_slug(slug).await?;
    Ok(Json(SearchKomikResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(router, "/api/komik/search/{slug}", search_slug)
}
crate::endpoint_plugin!("/api/komik/search/{slug}", search_slug, register);
