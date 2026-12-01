use axum::{Json, Router, extract::Query, http::StatusCode, routing::get};
use serde_json::Value;
use tracing::instrument;

use super::StalkParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

#[utoipa::path(get, path = "/stalk/youtube", tag = "stalk", operation_id = "stalk_youtube", params(StalkParams), responses((status = 200, description = "YouTube channel profile", body = Value), (status = 400, description = "Missing username"), (status = 502, description = "Upstream error")))]
#[instrument(skip_all, fields(params = ?params))]
pub async fn handler(
    Query(params): Query<StalkParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let username = params
        .username
        .or(params.user_id)
        .or(params.userid)
        .ok_or_else(|| AppError::BadRequest("Missing 'username' parameter".to_string()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_youtube_stalk(&username).await?),
    ))
}
fn route(router: Router) -> Router {
    router.route("/stalk/youtube", get(handler))
}
crate::endpoint_plugin!("/stalk/youtube", handler, route);
