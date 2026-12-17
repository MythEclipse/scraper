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
  <title>Scraper API — Swagger UI</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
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
