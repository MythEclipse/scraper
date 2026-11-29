use axum::{Json, Router, extract::Query, http::StatusCode, routing::get};
use serde_json::Value;
use tracing::instrument;

use super::StalkParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

#[utoipa::path(get, path = "/stalk/twitter", tag = "stalk", operation_id = "stalk_twitter", params(StalkParams), responses((status = 200, description = "Twitter/X user profile", body = Value), (status = 400, description = "Missing username"), (status = 502, description = "Upstream error")))]
#[instrument(skip_all, fields(params = ?params))]
pub async fn handler(
    Query(params): Query<StalkParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let username = params
        .username
        .ok_or_else(|| AppError::BadRequest("Missing 'username' parameter".to_string()))?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_twitter_stalk(&username).await?),
    ))
}
fn route(router: Router) -> Router {
    router.route("/stalk/twitter", get(handler))
}
crate::endpoint_plugin!("/stalk/twitter", handler, route);
