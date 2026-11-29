//! Axum handlers for image generation endpoints.
//!
//! Returns raw image bytes with the proper Content-Type.
use tracing::instrument;

use axum::body::Body;
use axum::extract::Query;
use axum::http::{StatusCode, header};
use axum::response::Response;

use super::BratParams;
use crate::core::app_error::AppError;
use crate::core::validation::validate;

/// GET /image/brat/animated?text=Hello
#[utoipa::path(
    get,
    path = "/image/brat/animated",
    tag = "image",
    operation_id = "image_brat_animated",
    params(BratParams),
    responses(
        (status = 200, description = "Animated brat image (GIF)", body = Vec<u8>),
        (status = 400, description = "Missing text"),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn brat_animated_handler(Query(params): Query<BratParams>) -> Result<Response, AppError> {
    let params = validate(params)?;
    let text = params
        .text
        .ok_or_else(|| AppError::BadRequest("text parameter is required".into()))?;
    let bytes = super::repository::fetch_brat_animated(&text).await?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/gif")
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("build response: {e}")))
}
fn register(r: axum::Router) -> axum::Router {
    r.route(
        "/image/brat/animated",
        axum::routing::get(brat_animated_handler),
    )
}
crate::endpoint_plugin!("/image/brat/animated", brat_animated_handler, register);
