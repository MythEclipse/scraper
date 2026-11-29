//! Miscellaneous data endpoints.
use crate::core::app_error::AppError;
use axum::{Json, http::StatusCode};
use serde_json::Value;
use tracing::instrument;
/// GET /misc/kurs-bca
#[utoipa::path(
    get,
    path = "/misc/kurs-bca",
    tag = "misc",
    operation_id = "kurs_bca",
    responses(
        (status = 200, description = "BCA exchange rates", body = Value),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all)]
pub async fn kurs_bca_handler() -> Result<(StatusCode, Json<Value>), AppError> {
    let result = super::repository::fetch_kurs_bca().await?;
    Ok((StatusCode::OK, Json(result)))
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/misc/kurs-bca", axum::routing::get(kurs_bca_handler))
}
crate::endpoint_plugin!("/misc/kurs-bca", kurs_bca_handler, register);
