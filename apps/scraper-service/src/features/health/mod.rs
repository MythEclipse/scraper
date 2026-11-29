//! Health check plugin.
use axum::{Json, http::StatusCode};
use serde::Serialize;
use tracing::instrument;
use utoipa::ToSchema;
#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}
/// GET /health — liveness probe.
#[utoipa::path(get, path = "/health", tag = "service", operation_id = "health_check", responses((status = 200, description = "Service is alive", body = HealthResponse)))]
#[instrument(skip_all)]
pub async fn health_check() -> (StatusCode, Json<HealthResponse>) {
    (
        StatusCode::OK,
        Json(HealthResponse {
            status: "ok".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        }),
    )
}
fn register(r: axum::Router) -> axum::Router {
    r.route("/health", axum::routing::get(health_check))
}
crate::endpoint_plugin!("/health", health_check, register);
