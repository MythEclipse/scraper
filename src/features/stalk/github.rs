use laravel::http::{Json, Query, StatusCode};
use serde_json::Value;
use tracing::instrument;

use crate::core::app_error::AppError;
use crate::core::validation::validate;

use super::StalkParams;

#[utoipa::path(
    get,
    path = "/stalk/github",
    tag = "stalk",
    operation_id = "stalk_github",
    params(StalkParams),
    responses(
        (status = 200, description = "GitHub user profile", body = Value),
        (status = 400, description = "Missing username"),
        (status = 502, description = "Upstream error"),
    )
)]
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
        Json(super::repository::fetch_github_stalk(&username).await?),
    ))
}
