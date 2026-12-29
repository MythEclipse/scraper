use laravel::http::{Json, Query, StatusCode};
use serde_json::Value;
use tracing::instrument;

use super::StalkParams;
use crate::core::app_error::AppError;
use crate::core::validation::{require, validate};

#[utoipa::path(get, path = "/stalk/youtube", tag = "stalk", operation_id = "stalk_youtube", params(StalkParams), responses((status = 200, description = "YouTube channel profile", body = Value), (status = 400, description = "Missing username"), (status = 502, description = "Upstream error")))]
#[instrument(skip_all, fields(params = ?params))]
pub async fn handler(
    Query(params): Query<StalkParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let username = require(
        params
            .username
            .as_ref()
            .or(params.user_id.as_ref())
            .or(params.userid.as_ref()),
        "username",
    )?;
    Ok((
        StatusCode::OK,
        Json(super::repository::fetch_youtube_stalk(&username).await?),
    ))
}
