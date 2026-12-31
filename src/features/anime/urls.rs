//! Otakudesu base URL with automatic `otakudesu.io` portal discovery.
//!
//! Defaults to `https://otakudesu.host` (overridable via `OTAKUDESU_BASE_URL`).
//! `https://otakudesu.io/` is the sole authoritative portal page whose redirect
//! button (`<a id='skip' href='...'>`), timer (`location.href = '...'`), or
//! meta refresh always point to the currently active official Otakudesu domain.
//! Web search fallback is intentionally not used because search results
//! frequently return unofficial clone domains.

use std::env;
use std::sync::{LazyLock, RwLock};
use std::time::{Duration, Instant};

use regex::Regex;
use tracing::{debug, warn};
use url::Url;

use crate::core::scraping::parsing_utils::{parse_html, selector};
use crate::core::scraping::pattern::CachedPattern;
use crate::core::scraping::proxy_fetch::fetch_with_proxy;

/// Official portal page that points to the currently active Otakudesu domain.
pub const OTAKUDESU_PORTAL_URL: &str = "https://otakudesu.io/";

/// Canonical initial base URL, stored without a trailing slash.
pub const OTAKUDESU_BASE_URL: &str = "https://otakudesu.host";

/// Minimum delay between cold-start portal discovery attempts when the portal is unreachable.
const PORTAL_DISCOVERY_COOLDOWN: Duration = Duration::from_secs(300);

static LOCATION_HREF_RE: CachedPattern<Regex> =
    CachedPattern::new(r#"(?i)location\.href\s*=\s*['"]([^'"]+)['"]"#);
static ANY_OTAKUDESU_HREF_RE: CachedPattern<Regex> =
    CachedPattern::new(r#"(?i)\bhref\s*=\s*['"](https?://[^'"]*otakudesu[^'"]*)['"]"#);

static ACTIVE_BASE_URL: LazyLock<RwLock<Option<String>>> = LazyLock::new(|| RwLock::new(None));
static PORTAL_LAST_ATTEMPT: LazyLock<RwLock<Option<Instant>>> = LazyLock::new(|| RwLock::new(None));

fn normalize_base(raw: &str) -> String {
    raw.trim().trim_end_matches('/').to_string()
}

/// The active base URL, without a trailing slash.
pub fn base_url() -> String {
    if let Ok(guard) = ACTIVE_BASE_URL.read()
        && let Some(active) = guard.as_deref()
    {
        return active.to_string();
    }

    env::var("OTAKUDESU_BASE_URL")
        .map(|s| normalize_base(&s))
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| OTAKUDESU_BASE_URL.to_string())
}

/// Extract `scheme://host[:port]` from a URL without a trailing slash.
pub fn origin_of(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return None,
    }
    let host = parsed.host_str()?;
    match parsed.port() {
        Some(port) => Some(format!("{}://{}:{}", parsed.scheme(), host, port)),
        None => Some(format!("{}://{}", parsed.scheme(), host)),
    }
}

/// Returns `true` only for valid `otakudesu.<tld>` (or `www.otakudesu.<tld>`)
/// origins, rejecting the `otakudesu.io` portal, lookalike hosts, and unrelated
/// redirect targets (such as ISP block pages or social links).
pub fn is_valid_otakudesu_origin(raw_url: &str) -> bool {
    let Some(parsed) = Url::parse(raw_url).ok() else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let lower = host.to_ascii_lowercase();
    if lower == "otakudesu.io" || lower.ends_with(".otakudesu.io") {
        return false;
    }
    let stripped = lower.strip_prefix("www.").unwrap_or(&lower);
    stripped.starts_with("otakudesu.")
        && stripped.len() > "otakudesu.".len()
        && !stripped.ends_with('.')
}

/// Set the process-wide active base URL when `new_base` is a valid Otakudesu origin.
pub fn set_active_base_url(new_base: &str) -> bool {
    let Some(origin) = origin_of(new_base) else {
        return false;
    };
    if !is_valid_otakudesu_origin(&origin) {
        return false;
    }
    if let Ok(mut guard) = ACTIVE_BASE_URL.write() {
        *guard = Some(origin);
        return true;
    }
    false
}

/// Update the active base URL if a redirect landed on a different valid `otakudesu.*` origin.
pub fn maybe_update_active_base_url(final_url: &str) -> Option<String> {
    if !is_valid_otakudesu_origin(final_url) {
        return None;
    }
    let origin = origin_of(final_url)?;
    if origin.eq_ignore_ascii_case(&base_url()) {
        return None;
    }
    if set_active_base_url(&origin) {
        Some(origin)
    } else {
        None
    }
}

fn extract_meta_refresh_url(content: &str) -> Option<&str> {
    let lower = content.to_ascii_lowercase();
    let idx = lower.find("url=")?;
    let raw = content[idx + 4..].trim();
    let raw = raw
        .split(';')
        .next()
        .unwrap_or(raw)
        .trim()
        .trim_matches(|c| c == '"' || c == '\'');
    if raw.is_empty() { None } else { Some(raw) }
}

/// Extract the active rotated `otakudesu.*` origin from the `otakudesu.io` portal HTML.
///
/// Checks, in order:
/// 1. `<a id="skip" href="...">` redirect button (attribute order independent)
/// 2. `location.href = '...'` JS redirect timer
/// 3. `<meta http-equiv="refresh" content="...;url=...">`
/// 4. Any valid `otakudesu.*` anchor `href`
/// 5. Fallback regex over `href="..."` (e.g. `<link rel="icon" href="...">`)
pub fn extract_portal_target_origin(html: &str) -> Option<String> {
    let doc = parse_html(html);

    if let Some(skip_sel) = selector("a#skip[href]") {
        for el in doc.select(&skip_sel) {
            if let Some(href) = el.value().attr("href")
                && is_valid_otakudesu_origin(href)
                && let Some(origin) = origin_of(href)
            {
                return Some(origin);
            }
        }
    }

    if let Ok(re) = LOCATION_HREF_RE.get() {
        for caps in re.captures_iter(html) {
            let Some(href) = caps.get(1).map(|m| m.as_str()) else {
                continue;
            };
            if is_valid_otakudesu_origin(href)
                && let Some(origin) = origin_of(href)
            {
                return Some(origin);
            }
        }
    }

    if let Some(meta_sel) = selector("meta[http-equiv][content]") {
        for el in doc.select(&meta_sel) {
            let Some(http_equiv) = el.value().attr("http-equiv") else {
                continue;
            };
            if !http_equiv.eq_ignore_ascii_case("refresh") {
                continue;
            }
            if let Some(content) = el.value().attr("content")
                && let Some(href) = extract_meta_refresh_url(content)
                && is_valid_otakudesu_origin(href)
                && let Some(origin) = origin_of(href)
            {
                return Some(origin);
            }
        }
    }

    if let Some(anchor_sel) = selector("a[href]") {
        for el in doc.select(&anchor_sel) {
            if let Some(href) = el.value().attr("href")
                && is_valid_otakudesu_origin(href)
                && let Some(origin) = origin_of(href)
            {
                return Some(origin);
            }
        }
    }

    if let Ok(re) = ANY_OTAKUDESU_HREF_RE.get() {
        for caps in re.captures_iter(html) {
            let Some(href) = caps.get(1).map(|m| m.as_str()) else {
                continue;
            };
            if is_valid_otakudesu_origin(href)
                && let Some(origin) = origin_of(href)
            {
                return Some(origin);
            }
        }
    }

    None
}

/// Fetch `https://otakudesu.io/` and return the rotated target origin it points to.
pub async fn discover_base_url_from_portal() -> Option<String> {
    debug!(
        "[Otakudesu] Fetching official portal {} to resolve active mirror",
        OTAKUDESU_PORTAL_URL
    );
    match fetch_with_proxy(OTAKUDESU_PORTAL_URL).await {
        Ok(response) => {
            if let Some(origin) = extract_portal_target_origin(&response.data) {
                debug!("[Otakudesu] Portal resolved active mirror to {}", origin);
                return Some(origin);
            }
            warn!("[Otakudesu] Portal HTML did not contain a valid otakudesu target URL");
            None
        }
        Err(err) => {
            warn!(
                "[Otakudesu] Failed to fetch portal {}: {}",
                OTAKUDESU_PORTAL_URL, err
            );
            None
        }
    }
}

/// On cold start (when neither `ACTIVE_BASE_URL` nor `OTAKUDESU_BASE_URL` is set),
/// resolve the active official domain from `https://otakudesu.io/` with a cooldown
/// so unreachable portal responses don't add latency to every request.
pub async fn resolve_initial_base_url_from_portal() -> Option<String> {
    if let Ok(guard) = ACTIVE_BASE_URL.read()
        && guard.is_some()
    {
        return None;
    }

    if env::var("OTAKUDESU_BASE_URL")
        .ok()
        .is_some_and(|s| !s.trim().is_empty())
    {
        return None;
    }

    if let Ok(mut guard) = PORTAL_LAST_ATTEMPT.write() {
        if guard.is_some_and(|last| last.elapsed() < PORTAL_DISCOVERY_COOLDOWN) {
            return None;
        }
        *guard = Some(Instant::now());
    }

    let origin = discover_base_url_from_portal().await?;
    if set_active_base_url(&origin) {
        Some(origin)
    } else {
        None
    }
}

/// Replace the scheme+host prefix of `url` with `new_base`, keeping path and query.
pub fn replace_base_url(url: &str, new_base: &str) -> String {
    let normalized_base = normalize_base(new_base);
    let Ok(parsed) = Url::parse(url) else {
        return url.to_string();
    };
    let mut rewritten = format!("{}{}", normalized_base, parsed.path());
    if let Some(query) = parsed.query() {
        rewritten.push('?');
        rewritten.push_str(query);
    }
    rewritten
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_the_host_domain() {
        assert_eq!(OTAKUDESU_BASE_URL, "https://otakudesu.host");
    }

    #[test]
    fn normalization_strips_trailing_slashes() {
        assert_eq!(base_url().trim_end_matches('/'), base_url());
    }

    #[test]
    fn validates_otakudesu_origins_and_rejects_placeholders() {
        assert!(is_valid_otakudesu_origin(
            "https://otakudesu.host/anime/foo"
        ));
        assert!(is_valid_otakudesu_origin("https://www.otakudesu.host/"));
        assert!(is_valid_otakudesu_origin("https://otakudesu.blog/"));
        assert!(!is_valid_otakudesu_origin("https://otakudesu.io/"));
        assert!(!is_valid_otakudesu_origin("https://www.otakudesu.io/"));
        assert!(!is_valid_otakudesu_origin("https://fakeotakudesu.com/"));
        assert!(!is_valid_otakudesu_origin("https://otakudesu-clone.xyz/"));
        assert!(!is_valid_otakudesu_origin(
            "https://www.facebook.com/otakudesu.fanshare"
        ));
        assert!(!is_valid_otakudesu_origin("https://internetpositif.id/"));
        assert!(!is_valid_otakudesu_origin("ftp://otakudesu.host/"));
    }

    #[test]
    fn set_active_base_url_rejects_invalid_and_portal_origins() {
        assert!(!set_active_base_url("https://otakudesu.io/"));
        assert!(!set_active_base_url("https://internetpositif.id/"));
        assert!(!set_active_base_url("https://fakeotakudesu.com/"));
    }

    #[test]
    fn replace_base_url_preserves_path_and_query() {
        assert_eq!(
            replace_base_url(
                "https://otakudesu.blog/search/naruto/?page=2",
                "https://otakudesu.host/"
            ),
            "https://otakudesu.host/search/naruto/?page=2"
        );
    }

    #[test]
    fn extracts_portal_target_from_redirect_button_timer_meta_and_icon() {
        let html_skip = r#"
            <a href="https://otakudesu.io/">Home</a>
            <a id='skip' href='https://otakudesu.host/' class='btn'>Go</a>
            <script>setTimeout("location.href = 'https://otakudesu.old/';",120000);</script>
        "#;
        assert_eq!(
            extract_portal_target_origin(html_skip),
            Some("https://otakudesu.host".to_string())
        );

        let html_skip_reversed = r#"
            <a href='https://otakudesu.host/' id='skip' class='btn'>Go</a>
        "#;
        assert_eq!(
            extract_portal_target_origin(html_skip_reversed),
            Some("https://otakudesu.host".to_string())
        );

        let html_timer = r#"
            <a href="https://www.facebook.com/otakudesu.fanshare">FB</a>
            <script>setTimeout("location.href = 'https://otakudesu.next/';",120000);</script>
        "#;
        assert_eq!(
            extract_portal_target_origin(html_timer),
            Some("https://otakudesu.next".to_string())
        );

        let html_meta = r#"
            <meta http-equiv="refresh" content="5;url=https://otakudesu.refresh/">
        "#;
        assert_eq!(
            extract_portal_target_origin(html_meta),
            Some("https://otakudesu.refresh".to_string())
        );

        let html_icon = r#"
            <link rel="icon" href="https://otakudesu.icon/wp-content/uploads/Otakudesu.png" />
        "#;
        assert_eq!(
            extract_portal_target_origin(html_icon),
            Some("https://otakudesu.icon".to_string())
        );

        let html_none = r#"
            <a href="https://otakudesu.io/">Self</a>
            <a href="https://www.facebook.com/otakudesu.fanshare">FB</a>
        "#;
        assert_eq!(extract_portal_target_origin(html_none), None);
    }
}
