//! Router assembly — the composition root for all HTTP routes.
//!
//! Routes come from the endpoint plugins, not from this file: each endpoint is
//! one file that registers its own route (see
//! [`crate::core::plugin`]). Adding an endpoint touches one plugin
//! file, never this one.

use axum::Router;
use tower_http::compression::{CompressionLayer, CompressionLevel};
use tower_http::cors::CorsLayer;
use utoipa_swagger_ui::SwaggerUi;

use crate::core::plugin;
use crate::observability::metrics::otel_metrics_middleware;
use crate::observability::openapi;
use crate::observability::telemetry::telemetry_middleware;

/// Build the main application router with all routes, middleware, and Swagger UI.
///
/// Handlers take no shared state: every one of them resolves its own
/// repository from the process-wide singletons, so there is nothing to inject.
///
/// Layer order matters. `telemetry_middleware` is added *last* so it is the
/// outermost layer: it then wraps the 404 handler as well as every real route,
/// and its `MatchedPath` lookup happens after routing has resolved the template.
pub fn build_router() -> Router {
    let openapi = openapi::combined();

    Router::new()
        // Dashboard endpoints are submitted to the same plugin registry as all
        // other routes; mounting them separately would register each twice.
        .merge(plugin::router())
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", openapi))
        .layer(axum::middleware::from_fn(otel_metrics_middleware))
        .layer(CompressionLayer::new().quality(CompressionLevel::Fastest))
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn(telemetry_middleware))
}
