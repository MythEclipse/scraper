//! Compiled-once regexes and CSS selectors for the platform downloaders.
//!
//! Literal patterns are validated by tests and compiled once per process.
//! Compilation errors are propagated rather than panicking in a request.

use crate::core::scraping::pattern::CachedPattern;
use regex::Regex;
use scraper::Selector;

macro_rules! patterns {
    ($($name:ident: $kind:ident = $pattern:expr;)*) => {
        $(
            pub(super) static $name: CachedPattern<$kind> = CachedPattern::new($pattern);
        )*
        #[cfg(test)]
        #[test]
        fn literal_patterns_compile() -> Result<(), crate::core::error::ScrapingError> {
            $($name.get()?;)*
            Ok(())
        }
    };
}

patterns! {
    // ── TikTok ────────────────────────────────────────────────────────────
    TIKTOK_SHORT_PATH: Regex = r"/([A-Za-z0-9_-]+)$";
    TIKTOK_VIDEO_ID: Regex = r"/video/(\d{15,25})";
    TIKTOK_HAS_VIDEO_PATH: Regex = r"/video/\d+";
    TIKTOK_GENERIC_VIDEO_ID: Regex = r"/video/(\d+)";
    TIKTOK_TITLE: Regex = r#"<title[^>]*>([^<]+)</title>"#;
    TIKTOK_AUTHOR: Regex = r#"data-author-name="([^"]+)""#;

    // ── Twitter / X ───────────────────────────────────────────────────────
    TWITTER_STATUS_ID: Regex = r"(?:twitter\.com|x\.com)/[^/]+/status/(\d+)";
    TW_VIDEO: Selector = "div.tw-video";
    TW_TEXT_LINK: Selector = "div.tw-right > div > p:nth-child(1) > a";
    TW_VIDEO_ITEM: Selector = "div.video-data > div > ul > li";
    TW_ITEM_VIDEO_LINK: Selector = "div > div:nth-child(2) > a";
    TW_ORIGIN_ITEM: Selector = "div.origin-top-right > ul > li";
    ANCHOR: Selector = "a";
    TW_ITEM_BODY: Selector = "div > div > div";

    // ── Pinterest / social ────────────────────────────────────────────────
    INSTAGRAM_URL: Regex = r"https?://(www\.)?instagram\.com/[^\s]+";

    // ── File hosts ────────────────────────────────────────────────────────
    MEGA_FILE_ID: Regex = r"file/([^#]+)";
    TERABOX_HOST: Regex = r"^https?://(?:www\.|1024)?terabox(?:app)?\.com";
    TERABOX_SURL: Regex = r"^https?://(?:www\.|1024)?terabox(?:app)?\.com/.*[?&]?surl=([a-zA-Z0-9_-]+)";
    PIXELDRAIN_ID: Regex = r"/[de]/([a-zA-Z0-9]+)";
    KRAKENFILES_ID: Regex = r"krakenfiles\.com/v/([A-Za-z0-9_-]+)";
    MEDIAFIRE_CDN: Regex = r"\$\.get\('([^']+)',";
    MEDIAFIRE_VIEWER_DATA: Regex = r"window\.viewer_data\s*=\s*(\{.*?\});";
    MEDIAFIRE_ID_PARAM: Regex = r"[?&]id=([a-zA-Z0-9_-]+)";
    MEDIAFIRE_DOWNLOAD_LINK: Selector = r"a#downloadButton";
    H1: Selector = "h1";

    // ── Misc ──────────────────────────────────────────────────────────────
    DANBOORU_POST_ID: Regex = r"danbooru\.donmai\.us/posts/(\d+)$";
    SPOTIFY_URL: Regex = r"https?://open\.spotify\.com/(?:intl-[a-zA-Z0-9-]+/)?(track|album|playlist)/([a-zA-Z0-9]+)";

    // ── YouTube ───────────────────────────────────────────────────────────
    // The five URL shapes in one pattern: a single scan replaces five
    // compile-and-scan rounds per call.
    YOUTUBE_VIDEO_ID: Regex = r"(?:youtube\.com/watch\?v=|youtu\.be/|youtube\.com/shorts/|youtube\.com/embed/|youtube\.com/v/)([a-zA-Z0-9_-]{11})";

    // ── TikTok embed page ─────────────────────────────────────────────────
    // Kept as three patterns: they differ in attribute ORDER, so each needs its
    // own capture position.
    TIKTOK_EMBED_VIDEO_TESTID_FIRST: Regex = r#"<video[^>]*data-testid="play-video"[^>]*src="([^"]+)""#;
    TIKTOK_EMBED_VIDEO_SRC_FIRST: Regex = r#"<video[^>]*src="([^"]+)"[^>]*data-testid="play-video""#;
    TIKTOK_EMBED_VIDEO_ANY: Regex = r#"<video[^>]*src="([^"]+)""#;

}
