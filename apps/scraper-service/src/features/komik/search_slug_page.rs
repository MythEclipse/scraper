use crate::core::app_error::AppError;
use crate::features::komik::model_extra::SearchKomikResponse;
use crate::features::komik::wiring;
use axum::Json;
use axum::extract::Path;
use tracing::{info, instrument};

/// GET /api/komik/search/{slug}/{page} — Paginated search results.
#[utoipa::path(
    get,
    path = "/api/komik/search/{slug}/{page}",
    tag = "komik",
    operation_id = "komik_search_slug_page",
    responses(
        (status = 200, description = "Search results with page", body = SearchKomikResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(slug = %slug, page = %page))]
pub async fn search_slug_page(
    Path((slug, page)): Path<(String, String)>,
) -> Result<Json<SearchKomikResponse>, AppError> {
    let page_num = page
        .parse::<u32>()
        .map_err(|_| AppError::ScraperError("Invalid page number".to_string()))?;
    info!(
        "Handling request for komik search slug: {} page: {}",
        slug, page_num
    );
    let (data, pagination) = wiring::use_cases().search_slug_page(slug, page_num).await?;
    Ok(Json(SearchKomikResponse {
        status: "Ok".to_string(),
        data: data.into_iter().collect(),
        pagination,
    }))
}
fn register(router: axum::Router) -> axum::Router {
    crate::core::plugin::register_endpoint(
        router,
        "/api/komik/search/{slug}/{page}",
        search_slug_page,
    )
}
crate::endpoint_plugin!(
    "/api/komik/search/{slug}/{page}",
    search_slug_page,
    register
);
