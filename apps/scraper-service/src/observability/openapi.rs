use utoipa::OpenApi;

/// The one merged document the router serves at `/api-docs/openapi.json`.
///
/// Every path and schema comes from the endpoint plugins: each plugin file
/// declares its route and its `#[utoipa::path]` metadata together, and
/// [`crate::core::plugin::openapi`] folds them into a single document.
/// This is the only place the document-level metadata (title, tags) is added,
/// so a route cannot be mounted without being documented.
///
/// Both the Swagger UI and the status dashboard read this, so the dashboard's
/// endpoint catalog cannot drift from the documentation: it *is* the
/// documentation, annotated with live counters.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Scraper API",
        version = "1.0.0",
        description = "High-performance scraping and CDN microservice"
    ),
    tags(
        (name = "anime", description = "Anime endpoints"),
        (name = "anime2", description = "Anime2 endpoints"),
        (name = "komik", description = "Komik endpoints"),
        (name = "download", description = "Media download endpoints (23 platforms)"),
        (name = "misc", description = "Miscellaneous utilities (currency, gold, server)"),
        (name = "stalk", description = "User profile stalking (GitHub, YT, Twitter)"),
        (name = "search", description = "Search endpoints (BMKG, prayer times, weather, YouTube, Google)"),
        (name = "tool", description = "Utility tools (WHOIS, IP lookup, URL shortener, tracking, hosting)"),
        (name = "image", description = "Image generation (brat static & animated)"),
        (name = "service", description = "Service metadata (health probe, dashboard)"),
    )
)]
struct DocumentMetadata;

pub fn combined() -> utoipa::openapi::OpenApi {
    let mut openapi = DocumentMetadata::openapi();
    openapi.merge(crate::core::plugin::openapi());
    openapi
}
