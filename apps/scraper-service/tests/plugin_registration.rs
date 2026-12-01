//! A plugin linked by a consumer must join routing, docs, and telemetry without
//! editing a central registration list, including the dense counter table.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use scraper_service::core::{plugin, router::build_router};
use scraper_service::observability::telemetry;
use tower::ServiceExt;

#[utoipa::path(
    get,
    path = "/__test/plugin",
    responses((status = 200, description = "Consumer plugin"))
)]
async fn handler() -> &'static str {
    "consumer plugin"
}

fn register(router: Router) -> Router {
    router.route("/__test/plugin", axum::routing::get(handler))
}

scraper_service::endpoint_plugin!("/__test/plugin", handler, register);

#[tokio::test]
async fn consumer_plugin_joins_routing_documentation_and_telemetry()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(
        plugin::endpoints()
            .iter()
            .any(|endpoint| endpoint.method == "GET" && endpoint.path == "/__test/plugin")
    );
    assert!(plugin::openapi().paths.paths.contains_key("/__test/plugin"));

    let response = build_router()
        .oneshot(
            Request::builder()
                .uri("/__test/plugin")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(response.into_body(), 1024).await?,
        "consumer plugin"
    );

    let snapshot = telemetry::snapshot_of("GET /__test/plugin").ok_or("plugin counter")?;
    assert_eq!(snapshot.requests, 1);
    assert_eq!(snapshot.ok, 1);
    assert_eq!(snapshot.in_flight, 0);
    assert_eq!(snapshot.last_status, 200);
    Ok(())
}
