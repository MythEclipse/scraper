//! The homepage and the public status dashboard, driven through the Laravel
//! Rust application.
//!
//! These assert the two things a unit test cannot: that the routes are actually
//! mounted, and that the telemetry middleware records a request made through
//! the full stack (routing -> middleware -> handler).

use laravel::Application;
use laravel::http::StatusCode;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Send one GET through the Laravel test client with a JSON accept header.
async fn get(app: &Application, uri: &str) -> laravel::testing::TestResponse {
    app.get(uri).header("accept", "application/json").await
}

async fn get_json(app: &Application, uri: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let response = get(app, uri).await;
    let status = response.status();
    let body = response.text();
    assert_eq!(status, StatusCode::OK, "{uri} returned {status}: {body}");
    serde_json::from_str(&body)
        .map_err(|error| format!("{uri} is not JSON: {error}; body: {body}").into())
}

#[laravel::test]
async fn homepage_is_served_as_html(app: Application) -> Result<(), Box<dyn std::error::Error>> {
    let response = get(&app, "/").await;

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response.header("content-type").unwrap_or_default();
    assert!(
        content_type.starts_with("text/html"),
        "homepage content type was {content_type}"
    );
    // Never cached: the page embeds live counters.
    assert_eq!(response.header("cache-control"), Some("no-store"));
    let body = response.text();
    assert!(body.starts_with("<!doctype html>"));
    assert!(body.contains("Monitor per endpoint"));
    // The monitor renders one row per documented endpoint.
    assert!(body.contains("data-key=\"GET /api/anime/detail/{slug}\""));
    assert!(body.contains("data-key=\"GET /health\""));
    Ok(())
}

#[laravel::test]
async fn status_json_describes_the_whole_public_surface(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = get_json(&app, "/api/status").await?;

    assert_eq!(json["service"]["name"], "scraper");
    assert!(
        json["service"]["documented_operations"]
            .as_u64()
            .unwrap_or(0)
            >= 79
    );
    assert!(json["counts"]["total"].as_u64().unwrap_or(0) >= 79);

    // The dashboard tells the operator where the numbers live, so a restart
    // that silently loses history is visible rather than inferred.
    let persistence = json["persistence"].as_str().unwrap_or("");
    assert!(
        persistence == "redis" || persistence == "memory",
        "unexpected persistence backend: {persistence}"
    );

    // `stale` is always present as a bucket, even when zero, so the rendered
    // detail line never reads `undefined`.
    assert!(json["counts"]["stale"].is_u64());

    let groups = json["groups"].as_array().ok_or("groups is an array")?;
    let tags: Vec<&str> = groups
        .iter()
        .filter_map(|group| group["tag"].as_str())
        .collect();
    for expected in [
        "anime", "anime2", "komik", "download", "image", "misc", "stalk", "search", "tool",
        "service",
    ] {
        assert!(tags.contains(&expected), "status is missing `{expected}`");
    }

    // Every endpoint carries the fields the dashboard renders.
    let first = &groups[0]["endpoints"][0];
    for field in [
        "key",
        "method",
        "path",
        "sample",
        "health",
        "requests",
        "error_rate",
        "avg_latency_ms",
    ] {
        assert!(!first[field].is_null(), "endpoint is missing `{field}`");
    }
    Ok(())
}

#[laravel::test]
async fn a_call_is_recorded_against_its_route_template(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    // A real handler, with its query parameter missing: it answers 400 without
    // touching any upstream, which is exactly the "alive but rejected" case the
    // monitor must surface as `warn`.
    let response = get(&app, "/tool/whois").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let json = get_json(&app, "/api/status").await?;
    let endpoint = find_endpoint(&json, "GET /tool/whois")
        .ok_or("the whois route is monitored even though it is not documented by tag")?;

    assert!(
        endpoint["requests"].as_u64().unwrap_or(0) >= 1,
        "the request was not counted: {endpoint}"
    );
    assert_eq!(endpoint["last_status"], 400);
    assert_eq!(endpoint["health"], "warn");
    assert_eq!(endpoint["client_errors"].as_u64(), Some(1));

    let stats = &json["stats"];
    assert!(stats["requests_total"].as_u64().unwrap_or(0) >= 1);
    assert_eq!(json["cold_start"], false);
    Ok(())
}

#[laravel::test]
async fn two_different_path_parameters_share_one_series(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    // Route-template keying is what stops the registry growing with traffic.
    // `/file/yt_merge/{filename}` rejects a traversal attempt before touching
    // any upstream or config, so this exercises the middleware alone.
    for name in ["a.mp4", "b.mp4"] {
        let response = get(&app, &format!("/file/yt_merge/{name}")).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    let json = get_json(&app, "/api/status").await?;
    let endpoint = find_endpoint(&json, "GET /file/yt_merge/{filename}")
        .ok_or("the merged-file route is monitored")?;
    assert!(
        endpoint["requests"].as_u64().unwrap_or(0) >= 2,
        "both filenames must fold into one series: {endpoint}"
    );
    assert!(
        find_endpoint(&json, "GET /file/yt_merge/a.mp4").is_none(),
        "the registry keyed on the raw URI instead of the route template"
    );
    Ok(())
}

#[laravel::test]
async fn the_dashboards_own_traffic_is_not_counted(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    // Poll the dashboard the way the page does, then prove it did not show up.
    for _ in 0..3 {
        let response = get(&app, "/api/status").await;
        assert_eq!(response.status(), StatusCode::OK);
    }
    let response = get(&app, "/").await;
    assert_eq!(response.status(), StatusCode::OK);

    let json = get_json(&app, "/api/status").await?;
    assert!(
        find_endpoint(&json, "GET /api/status").is_none(),
        "the status endpoint counted its own polling"
    );
    assert!(
        find_endpoint(&json, "GET /").is_none(),
        "the homepage counted its own renders"
    );
    Ok(())
}

#[laravel::test]
async fn health_stays_a_monitored_public_endpoint(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    let response = get(&app, "/health").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.text().contains("\"status\":\"ok\""));

    let json = get_json(&app, "/api/status").await?;
    let endpoint = find_endpoint(&json, "GET /health").ok_or("/health is monitored")?;
    assert_eq!(endpoint["health"], "ok");
    assert_eq!(endpoint["last_status"], 200);
    Ok(())
}

#[laravel::test]
async fn openapi_document_covers_every_mounted_module(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = get_json(&app, "/api-docs/openapi.json").await?;
    let paths = json["paths"].as_object().ok_or("paths is an object")?;

    for path in [
        "/api/anime",
        "/api/anime2",
        "/api/komik/genre_list",
        "/download",
        "/misc/server-info",
        "/stalk/github",
        "/search/bmkg",
        "/tool/whois",
        "/image/brat",
        "/health",
    ] {
        assert!(paths.contains_key(path), "OpenAPI is missing `{path}`");
    }
    Ok(())
}

#[laravel::test]
async fn endpoints_without_the_terabox_resolver_are_not_advertised_or_mounted(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    let openapi = get_json(&app, "/api-docs/openapi.json").await?;
    let paths = openapi["paths"].as_object().ok_or("paths is an object")?;

    for path in ["/download/terabox", "/proxy/terabox"] {
        assert!(
            !paths.contains_key(path),
            "OpenAPI still advertises `{path}`"
        );
        let response = get(&app, path).await;
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "`{path}` is still mounted"
        );
    }
    Ok(())
}

#[laravel::test]
async fn favicon_is_served_so_the_page_makes_no_failing_request(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    for path in ["/favicon.svg", "/favicon.ico"] {
        let response = get(&app, path).await;
        assert_eq!(response.status(), StatusCode::OK, "{path} must not 404");
        assert!(
            response
                .header("content-type")
                .unwrap_or_default()
                .starts_with("image/svg+xml"),
            "{path} has the wrong content type"
        );
        assert!(
            response.text().contains("<svg"),
            "{path} did not return an icon"
        );
    }

    // An icon fetch is browser plumbing, not API traffic.
    let json = get_json(&app, "/api/status").await?;
    assert!(find_endpoint(&json, "GET /favicon.ico").is_none());
    assert!(find_endpoint(&json, "GET /favicon.svg").is_none());
    Ok(())
}

#[laravel::test]
async fn homepage_declares_the_icon_it_serves(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    let body = get(&app, "/").await.text();
    assert!(body.contains("rel=\"icon\" href=\"/favicon.svg\""));
    assert!(body.contains("rel=\"icon\" href=\"/favicon.ico\""));
    assert!(body.contains("rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\""));
    assert!(body.contains("rel=\"manifest\" href=\"/site.webmanifest\""));
    assert!(body.contains(
        "property=\"og:image\" content=\"https://scraper.asepharyana.my.id/og-image.png\""
    ));
    assert!(body.contains("name=\"twitter:card\" content=\"summary_large_image\""));
    assert!(body.contains("application/ld+json"));
    assert!(body.contains("rel=\"canonical\" href=\"https://scraper.asepharyana.my.id/\""));
    Ok(())
}

#[laravel::test]
async fn pixelated_branding_and_seo_assets_are_served(
    app: Application,
) -> Result<(), Box<dyn std::error::Error>> {
    let svg = get(&app, "/favicon.svg").await;
    assert_eq!(svg.status(), StatusCode::OK);
    assert!(svg.text().contains("crispEdges"));

    for path in [
        "/og-image.png",
        "/apple-touch-icon.png",
        "/icon-192.png",
        "/icon-512.png",
    ] {
        let response = get(&app, path).await;
        assert_eq!(response.status(), StatusCode::OK, "{path} must return 200");
        assert!(
            response
                .header("content-type")
                .unwrap_or_default()
                .starts_with("image/png"),
            "{path} has wrong content type"
        );
        assert!(
            response.bytes().starts_with(b"\x89PNG\r\n\x1a\n"),
            "{path} is not a valid PNG"
        );
    }

    let manifest = get(&app, "/site.webmanifest").await;
    assert_eq!(manifest.status(), StatusCode::OK);
    assert!(manifest.text().contains("Scraper API"));

    let robots = get(&app, "/robots.txt").await;
    assert_eq!(robots.status(), StatusCode::OK);
    assert!(
        robots
            .text()
            .contains("Sitemap: https://scraper.asepharyana.my.id/sitemap.xml")
    );

    let sitemap = get(&app, "/sitemap.xml").await;
    assert_eq!(sitemap.status(), StatusCode::OK);
    assert!(
        sitemap
            .text()
            .contains("<loc>https://scraper.asepharyana.my.id/</loc>")
    );

    let json = get_json(&app, "/api/status").await?;
    for path in [
        "GET /og-image.png",
        "GET /apple-touch-icon.png",
        "GET /site.webmanifest",
        "GET /robots.txt",
        "GET /sitemap.xml",
    ] {
        assert!(
            find_endpoint(&json, path).is_none(),
            "{path} should not be counted as API traffic"
        );
    }
    Ok(())
}

/// Find one endpoint row in the status snapshot, searching every group.
fn find_endpoint<'a>(snapshot: &'a Value, key: &str) -> Option<&'a Value> {
    snapshot["groups"]
        .as_array()?
        .iter()
        .flat_map(|group| {
            group["endpoints"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or(&[])
        })
        .find(|endpoint| endpoint["key"] == key)
}
