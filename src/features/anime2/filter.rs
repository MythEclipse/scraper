use crate::core::app_error::AppError;
use crate::core::validation::validate;
use crate::features::anime2::model::{FilterResponse, FiltersApplied};
use crate::features::anime2::wiring;
use laravel::http::{Json, Query};
use serde::Serialize;
use tracing::{info, instrument};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Clone, IntoParams, ToSchema, Serialize)]
#[laravel::query]
pub struct FilterQuery {
    pub page: Option<u32>,
    pub genre: Option<String>,
    pub status: Option<String>,
    pub r#type: Option<String>,
    pub order: Option<String>,
}
crate::impl_validated_request!(FilterQuery { genre: (1, 64) });

#[utoipa::path(
    get,
    path = "/api/anime2/filter",
    tag = "anime2",
    operation_id = "anime2_filter",
    params(FilterQuery),
    responses(
        (status = 200, description = "Filter results", body = FilterResponse),
        (status = 500, description = "Internal Server Error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn filter(Query(params): Query<FilterQuery>) -> Result<Json<FilterResponse>, AppError> {
    let params = validate(params)?;
    info!("Handling request for anime2 filter");
    let page = params.page.unwrap_or(1);
    let genre = params.genre.clone();
    let status = params.status.clone();
    let anime_type = params.r#type.clone();
    let order = params.order.clone().unwrap_or_else(|| "update".to_string());

    let (data, pagination) = wiring::use_cases()
        .filter(
            page,
            genre.clone(),
            status.clone(),
            anime_type.clone(),
            order.clone(),
        )
        .await?;
    Ok(Json(FilterResponse {
        success: true,
        data: data.into_iter().collect(),
        pagination,
        filters_applied: FiltersApplied {
            genre,
            status,
            r#type: anime_type,
            order: Some(order),
        },
        status: "Ok".to_string(),
    }))
}
