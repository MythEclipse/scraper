//! Otakudesu base URL with automatic keyless web-search discovery.
//!
//! Defaults to `https://otakudesu.host` (overridable via `OTAKUDESU_BASE_URL`).
//! When the active domain 301-redirects to a newer `otakudesu.*` origin, or dies,
//! the repository updates the process-wide active base URL automatically —
//! discovering replacement mirrors through the app's keyless web search
//! (Google/Bing HTML) rather than a hardcoded fallback list.

use std::env;
use std::sync::{LazyLock, RwLock};

use serde_json::Value;
use tracing::{debug, warn};
use url::Url;

use crate::features::search::repository::fetch_google;

/// Canonical initial base URL, stored without a trailing slash.
pub const OTAKUDESU_BASE_URL: &str = "https://otakudesu.host";

/// Query passed to keyless web search when discovering a live Otakudesu mirror.
const DISCOVERY_SEARCH_QUERY: &str = "otakudesu nonton anime sub indo";

static ACTIVE_BASE_URL: LazyLock<RwLock<Option<String>>> = LazyLock::new(|| RwLock::new(None));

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

/// Returns `true` only for valid `otakudesu.*` origins, rejecting known dead
/// placeholders (`otakudesu.io`) and unrelated redirect targets (block pages).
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
    lower.contains("otakudesu") && lower != "otakudesu.io" && !lower.ends_with(".otakudesu.io")
}

/// Set the process-wide active base URL when `new_base` is a valid HTTP(S) origin.
pub fn set_active_base_url(new_base: &str) -> bool {
    let Some(origin) = origin_of(new_base) else {
        return false;
    };
    if origin.to_ascii_lowercase().contains("otakudesu.io") {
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

/// Extract deduplicated `otakudesu.*` origins from keyless web search JSON results.
pub fn extract_otakudesu_origins(results: &Value, exclude_origin: Option<&str>) -> Vec<String> {
    let Some(items) = results.as_array() else {
        return Vec::new();
    };

    let mut origins = Vec::new();
    for item in items {
        let Some(link) = item.get("link").and_then(Value::as_str) else {
            continue;
        };
        if !is_valid_otakudesu_origin(link) {
            continue;
        }
        let Some(origin) = origin_of(link) else {
            continue;
        };
        if exclude_origin.is_some_and(|ex| origin.eq_ignore_ascii_case(ex)) {
            continue;
        }
        if !origins
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&origin))
        {
            origins.push(origin);
        }
    }

    origins
}

/// Discover live Otakudesu mirror origins via keyless web search (Google/Bing HTML).
pub async fn discover_base_urls_via_search(exclude_origin: Option<&str>) -> Vec<String> {
    debug!(
        "[Otakudesu] Searching for active mirror via keyless web search (query='{}')",
        DISCOVERY_SEARCH_QUERY
    );

    match fetch_google(DISCOVERY_SEARCH_QUERY).await {
        Ok(results) => {
            let discovered = extract_otakudesu_origins(&results, exclude_origin);
            debug!(
                "[Otakudesu] Keyless web search discovered {} candidate origins: {:?}",
                discovered.len(),
                discovered
            );
            discovered
        }
        Err(err) => {
            warn!("[Otakudesu] Keyless web search failed: {}", err);
            Vec::new()
        }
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
    use serde_json::json;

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
        assert!(is_valid_otakudesu_origin("https://otakudesu.blog/"));
        assert!(!is_valid_otakudesu_origin("https://otakudesu.io/"));
        assert!(!is_valid_otakudesu_origin("https://internetpositif.id/"));
        assert!(!is_valid_otakudesu_origin("ftp://otakudesu.host/"));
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
    fn extracts_deduplicated_origins_from_search_results() {
        let results = json!([
            { "link": "https://otakudesu.blog/anime/dead/" },
            { "link": "https://otakudesu.host/ongoing-anime/" },
            { "link": "https://otakudesu.host/complete-anime/" },
            { "link": "https://otakudesu.io/" },
            { "link": "https://example.com/not-otakudesu" },
            { "link": "https://otakudesu.best/" }
        ]);

        let origins = extract_otakudesu_origins(&results, Some("https://otakudesu.blog"));
        assert_eq!(
            origins,
            vec![
                "https://otakudesu.host".to_string(),
                "https://otakudesu.best".to_string(),
            ]
        );
    }
}
