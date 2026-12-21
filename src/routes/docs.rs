//! OpenAPI document and Swagger UI routes.

use axum::Json;
use axum::response::{Html, IntoResponse, Response};

/// `GET /api-docs/openapi.json` — the merged OpenAPI document.
pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(crate::observability::openapi::combined())
}

/// `GET /docs` — Swagger UI shell that loads the local OpenAPI document.
pub async fn swagger_ui() -> Response {
    Html(SWAGGER_HTML).into_response()
}

const SWAGGER_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <meta name="theme-color" content="#04070b" />
  <meta name="description" content="Interactive OpenAPI & Swagger documentation for Scraper API — anime, comics, media downloads, search, and utilities." />
  <meta name="robots" content="index, follow" />
  <link rel="canonical" href="https://scraper.asepharyana.my.id/docs" />
  <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
  <link rel="icon" href="/favicon.ico" sizes="any" />
  <link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180" />
  <link rel="manifest" href="/site.webmanifest" />
  <meta property="og:type" content="website" />
  <meta property="og:site_name" content="Scraper API" />
  <meta property="og:title" content="Scraper API — Swagger UI Documentation" />
  <meta property="og:description" content="Interactive OpenAPI reference for every Scraper API endpoint." />
  <meta property="og:url" content="https://scraper.asepharyana.my.id/docs" />
  <meta property="og:image" content="https://scraper.asepharyana.my.id/og-image.png" />
  <meta property="og:image:width" content="1200" />
  <meta property="og:image:height" content="630" />
  <meta name="twitter:card" content="summary_large_image" />
  <meta name="twitter:title" content="Scraper API — Swagger UI Documentation" />
  <meta name="twitter:image" content="https://scraper.asepharyana.my.id/og-image.png" />
  <title>Scraper API — Swagger UI</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
  <style>
    body { margin: 0; }
    .scraper-topbar {
      display: flex; align-items: center; justify-content: space-between;
      padding: 10px 20px; background: #04070b; border-bottom: 1px solid #1a3540;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    }
    .scraper-topbar a { color: #3fe0c4; text-decoration: none; font-size: 12px; letter-spacing: .08em; }
    .scraper-topbar a:hover { text-decoration: underline; }
    .scraper-brand { display: inline-flex; align-items: center; gap: 10px; color: #e9f3f4; font-weight: 700; font-size: 13px; letter-spacing: .2em; }
    .scraper-brand img { width: 24px; height: 24px; image-rendering: pixelated; display: block; }
    .scraper-brand span { color: #3fe0c4; }
  </style>
</head>
<body>
  <header class="scraper-topbar">
    <a class="scraper-brand" href="/"><img src="/favicon.svg" alt="Scraper API logo" width="24" height="24" />SCRAPER <span>API</span></a>
    <a href="/">← Live Status</a>
  </header>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    window.onload = function () {
      window.ui = SwaggerUIBundle({ url: "/api-docs/openapi.json", dom_id: "#swagger-ui" });
    };
  </script>
</body>
</html>
"##;
