//! Instagram / Facebook / Threads downloaders backed by snapsave.app.

use crate::core::error::ScrapingError;
use crate::core::http::validate_public_http_url;
use crate::features::download::model::{DownloadResult, MediaItem, MediaType};

use super::misc::fetch_all_in_one;
use super::shared::{run_playwright_scraper, run_ytdlp_json, ytdlp_to_download_result};

fn has_domain_suffix(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

/// SnapSave parser — extracts Instagram/Facebook media via snapsave.app.
/// Uses downr.org as fallback for robustness, then Playwright browser scraping.
pub(crate) async fn fetch_snapsave(url: &str) -> Result<DownloadResult, ScrapingError> {
    let parsed = validate_public_http_url(url)
        .map_err(|e| ScrapingError::Http(format!("Rejected URL: {e}")))?;
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let valid_fb = has_domain_suffix(&host, "facebook.com") || has_domain_suffix(&host, "fb.watch");
    let valid_ig =
        has_domain_suffix(&host, "instagram.com") || has_domain_suffix(&host, "threads.net");

    if !valid_fb && !valid_ig {
        return Ok(DownloadResult::error(
            "Link Url not valid — only Instagram and Facebook URLs are supported",
        ));
    }

    // Try well-known scrapers in order — Playwright is a LAST resort (heavy,
    // slow, and its naive response-harvesting returns many broken/404 links
    // mixed with the one good URL, which is exactly the "link exists but can't
    // download" bug we've seen).
    //
    // 1) yt-dlp facebook extractor — authoritative, returns direct fbcdn
    //    progressive URLs with REAL title/format metadata and only the working
    //    scales (sd + hd, no junk). Also handles /reel, /watch, /videos,
    //    story.php, video.php, fb.watch URL shapes.
    if let Ok(yt) = run_ytdlp_json(url, &["-f", "bestvideo+bestaudio/best"]).await
        && let Some(res) = ytdlp_to_download_result(&yt)
        && !res.media.is_empty()
    {
        return Ok(res);
    }

    // 2) downr.org all-in-one (same provider as Shirokami's /fbdl)
    match fetch_all_in_one(url).await {
        Ok(result) if !result.media.is_empty() => return Ok(result),
        Ok(_) => {}
        Err(e) => {
            tracing::warn!(url = %url, error = %e, "downr.org failed, trying Playwright fallback");
        }
    }

    // 3) Playwright browser scraping to extract video URLs
    let platform = if valid_ig { "instagram" } else { "facebook" };
    let data = run_playwright_scraper(url, platform).await?;

    // Build result from Playwright scraper output
    let title = data
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let mut result = DownloadResult::success(title);
    result.provider = data
        .get("provider")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let media_arr = data.get("media").and_then(|v| v.as_array());
    if let Some(medias) = media_arr {
        for m in medias {
            let u = m
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            // Drop Playwright-harvested links that are actually broken
            // byte-range chunks (fbcdn URLs with bytestart=…byteend=… that
            // return tiny 200 responses — they 404 or return an HTML error
            // page when fetched as a whole), and the empty-string url.
            if u.is_empty() || u.contains("bytestart=") {
                continue;
            }
            let item = MediaItem {
                url: u,
                quality: None,
                file_type: m.get("ext").and_then(|v| v.as_str()).map(|e| match e {
                    "mp4" | "m3u8" => MediaType::Video,
                    "mp3" | "m4a" => MediaType::Audio,
                    _ => MediaType::Video,
                }),
                extension: m.get("ext").and_then(|v| v.as_str()).map(|s| s.to_string()),
                thumbnail: None,
                file_size: None,
                size_bytes: None,
                frame_width: None,
                frame_height: None,
                note: None,
            };
            result.media.push(item);
        }
    }

    // De-duplicate by URL (Playwright harvests the same CDN file at many
    // byte-ranges, and the primary URL appears multiple times).
    {
        let mut seen = std::collections::HashSet::new();
        result.media.retain(|m| seen.insert(m.url.clone()));
    }

    if result.media.is_empty() {
        return Ok(DownloadResult::error(format!(
            "Failed to extract media from {} — server IP may be blocked by anti-bot protection",
            platform
        )));
    }

    Ok(result)
}
