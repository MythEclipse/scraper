//! Static pixelated branding icons and SEO metadata endpoints.
//!
//! Embedded into the binary with `include_bytes!` so they are served reliably
//! in production containers where `public/` is not copied into the image.

use laravel::http::{IntoResponse, Response, header};

const OG_IMAGE_PNG: &[u8] = include_bytes!("assets/og-image.png");
const APPLE_TOUCH_ICON_PNG: &[u8] = include_bytes!("assets/apple-touch-icon.png");
const ICON_192_PNG: &[u8] = include_bytes!("assets/icon-192.png");
const ICON_512_PNG: &[u8] = include_bytes!("assets/icon-512.png");

const SITE_MANIFEST: &str = r##"{
  "name": "Scraper API — Live Status & Endpoint Monitor",
  "short_name": "Scraper API",
  "description": "Multi-source scraper API for anime, comics, social media, media downloads, and everyday utilities — monitored endpoint by endpoint.",
  "start_url": "/",
  "scope": "/",
  "display": "standalone",
  "background_color": "#04070b",
  "theme_color": "#04070b",
  "icons": [
    {
      "src": "/favicon.svg",
      "sizes": "any",
      "type": "image/svg+xml",
      "purpose": "any"
    },
    {
      "src": "/icon-192.png",
      "sizes": "192x192",
      "type": "image/png",
      "purpose": "any maskable"
    },
    {
      "src": "/icon-512.png",
      "sizes": "512x512",
      "type": "image/png",
      "purpose": "any maskable"
    }
  ]
}
"##;

const ROBOTS_TXT: &str = "\
User-agent: *
Allow: /
Sitemap: https://scraper.asepharyana.my.id/sitemap.xml
";

const SITEMAP_XML: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url>
    <loc>https://scraper.asepharyana.my.id/</loc>
    <changefreq>hourly</changefreq>
    <priority>1.0</priority>
  </url>
  <url>
    <loc>https://scraper.asepharyana.my.id/docs</loc>
    <changefreq>daily</changefreq>
    <priority>0.9</priority>
  </url>
  <url>
    <loc>https://scraper.asepharyana.my.id/api-docs/openapi.json</loc>
    <changefreq>daily</changefreq>
    <priority>0.6</priority>
  </url>
  <url>
    <loc>https://scraper.asepharyana.my.id/api/status</loc>
    <changefreq>always</changefreq>
    <priority>0.5</priority>
  </url>
  <url>
    <loc>https://scraper.asepharyana.my.id/health</loc>
    <changefreq>always</changefreq>
    <priority>0.3</priority>
  </url>
</urlset>
"##;

fn png_response(bytes: &'static [u8]) -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        bytes,
    )
        .into_response()
}

pub async fn og_image() -> Response {
    png_response(OG_IMAGE_PNG)
}

pub async fn apple_touch_icon() -> Response {
    png_response(APPLE_TOUCH_ICON_PNG)
}

pub async fn icon_192() -> Response {
    png_response(ICON_192_PNG)
}

pub async fn icon_512() -> Response {
    png_response(ICON_512_PNG)
}

pub async fn manifest() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/manifest+json"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        SITE_MANIFEST,
    )
        .into_response()
}

pub async fn robots() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        ROBOTS_TXT,
    )
        .into_response()
}

pub async fn sitemap() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        SITEMAP_XML,
    )
        .into_response()
}
