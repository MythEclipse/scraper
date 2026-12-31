// Proxy fetch logic with Redis cache AND Request Coalescing (SingleFlight)
// Updated for sync Redis API, reqwest API changes, and concurrency optimization.

use dashmap::DashMap;
use dashmap::mapref::entry::Entry;
use std::sync::LazyLock;
use tokio::sync::broadcast;
use tracing::{debug, error, warn};

use crate::core::error::ScrapingError;
use crate::core::http::is_internet_baik_block_page;
use crate::core::http_client::{fastvpnrelay_proxy_client, http_client};
use crate::core::redis_backend;

/// Very short TTL for highly volatile data (5 minutes).
const CACHE_TTL_VERY_SHORT: u64 = 300;

/// Default base URL for the fastvpnrelay control/region API.
pub const DEFAULT_FASTVPNRELAY_API_URL: &str = "https://relay.asepharyana.my.id";
/// Default egress region code (Singapore) for fastvpnrelay `/api/region`.
pub const DEFAULT_FASTVPNRELAY_REGION: &str = "SG";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FetchResult {
    pub data: String,
    pub content_type: Option<String>,
    #[serde(default)]
    pub final_url: Option<String>,
}

// Implement Display to allow .to_string()
impl std::fmt::Display for FetchResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "FetchResult {{ data: {}, content_type: {} }}",
            self.data,
            self.content_type.as_deref().unwrap_or("None")
        )
    }
}

// Global In-Flight Request Map for Request Coalescing
// Maps URL slug -> Broadcast Sender
static IN_FLIGHT: LazyLock<DashMap<String, broadcast::Sender<Result<FetchResult, String>>>> =
    LazyLock::new(DashMap::new);

/// Decode a response body into a `String` with a single copy.
///
/// `String::from_utf8` validates in place and hands the buffer back on failure,
/// so a valid page is a move rather than a validate-then-copy, and an invalid
/// one re-uses the same allocation for the lossy decode.
fn into_utf8(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(err) => {
            warn!("Response body is not valid UTF-8, using lossy conversion");
            String::from_utf8_lossy(err.as_bytes()).into_owned()
        }
    }
}

fn fastvpnrelay_enabled() -> bool {
    match std::env::var("FASTVPNRELAY_ENABLED") {
        Ok(v) => !matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "no" | "off"
        ),
        Err(_) => true,
    }
}

fn fastvpnrelay_api_url() -> String {
    std::env::var("FASTVPNRELAY_API_URL")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_FASTVPNRELAY_API_URL.to_string())
}

fn fastvpnrelay_region() -> String {
    std::env::var("FASTVPNRELAY_REGION")
        .ok()
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_alphabetic()))
        .unwrap_or_else(|| DEFAULT_FASTVPNRELAY_REGION.to_string())
}

fn fastvpnrelay_token() -> Option<String> {
    std::env::var("FASTVPNRELAY_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[derive(Debug, serde::Serialize)]
struct RegionRequestPayload<'a> {
    region: &'a str,
    target: &'a str,
    port: u16,
    method: &'a str,
    path: String,
}

#[derive(Debug, serde::Deserialize)]
struct RegionApiResponse {
    ok: bool,
    #[serde(default)]
    status: u16,
    #[serde(default)]
    body: String,
    #[serde(default)]
    error: Option<String>,
}

fn build_region_request_payload<'a>(
    region: &'a str,
    target_url: &'a reqwest::Url,
) -> Option<RegionRequestPayload<'a>> {
    let target = target_url.host_str()?;
    let port = target_url.port_or_known_default()?;
    let mut path = target_url.path().to_string();
    if path.is_empty() {
        path.push('/');
    }
    if let Some(query) = target_url.query() {
        path.push('?');
        path.push_str(query);
    }

    Some(RegionRequestPayload {
        region,
        target,
        port,
        method: "GET",
        path,
    })
}

// --- REDIS CACHE WRAPPER START ---
fn get_fetch_cache_key(slug: &str) -> String {
    format!("fetch:proxy:{slug}")
}

async fn get_cached_fetch(slug: &str) -> Result<Option<FetchResult>, ScrapingError> {
    let key = get_fetch_cache_key(slug);
    let bytes = redis_backend::get(&key)
        .await
        .map_err(|e| ScrapingError::Http(format!("Cache get failed for {}: {}", slug, e)))?;

    if let Some(bytes) = bytes {
        match serde_json::from_slice::<FetchResult>(&bytes) {
            Ok(parsed) => {
                debug!("[fetchWithProxy] Returning cached response for {}", slug);
                Ok(Some(parsed))
            }
            Err(_) => Ok(None),
        }
    } else {
        Ok(None)
    }
}

async fn set_cached_fetch(slug: &str, value: &FetchResult) -> Result<(), ScrapingError> {
    let key = get_fetch_cache_key(slug);
    let json = serde_json::to_vec(value)
        .map_err(|e| ScrapingError::Http(format!("cache encode failed: {e}")))?;

    // Use standardized TTL
    redis_backend::set(
        &key,
        json,
        Some(std::time::Duration::from_secs(CACHE_TTL_VERY_SHORT)),
    )
    .await
    .map_err(|e| ScrapingError::Http(format!("Cache set failed for {}: {}", slug, e)))
}
// --- REDIS CACHE WRAPPER END ---

/// Main entry point: Fetches with proxy, using Cache and Request Coalescing
pub async fn fetch_with_proxy(slug: &str) -> Result<FetchResult, ScrapingError> {
    // 1. Try Cache First
    if let Ok(Some(cached)) = get_cached_fetch(slug).await {
        return Ok(cached);
    }

    // 2. Request Coalescing (SingleFlight)
    //
    // The receiver is created BEFORE the leader task is spawned. A broadcast
    // channel with zero receivers drops the value it is sent, so subscribing
    // afterwards (the previous order) raced the leader: whenever the fetch
    // finished before the subscribe — always the case for a cache-warm or
    // fast-failing upstream — the send went nowhere and the leader then waited
    // on a channel that could never deliver, holding the request for the full
    // client timeout. Subscribing first makes that impossible.
    //
    // `entry` (not `get` + `insert`) makes leader election atomic: two requests
    // arriving in the same instant can no longer both decide they are the
    // leader and fetch the same page twice.
    let (tx, mut rx, is_leader) = match IN_FLIGHT.get(slug) {
        Some(in_flight) => {
            debug!("[Coalesce] Joining in-flight request for {}", slug);
            let tx = in_flight.value().clone();
            let rx = tx.subscribe();
            (tx, rx, false)
        }
        None => match IN_FLIGHT.entry(slug.to_string()) {
            Entry::Occupied(occupied) => {
                debug!("[Coalesce] Joining in-flight request for {}", slug);
                let tx = occupied.get().clone();
                let rx = tx.subscribe();
                (tx, rx, false)
            }
            Entry::Vacant(vacant) => {
                debug!("[Coalesce] Starting leader request for {}", slug);
                let (tx, rx) = broadcast::channel(1); // Capacity 1 is enough for a single result
                vacant.insert(tx.clone());
                (tx, rx, true)
            }
        },
    };

    // The map holds its own sender clone, so this one is only needed by the
    // leader task. Followers drop theirs: a live sender held by a waiter keeps
    // the channel open, which would turn a lost leader into a hang instead of a
    // closed channel.
    if is_leader {
        let slug_owned = slug.to_string();

        // Leader task: detached tokio task bounded by the global fetch
        // concurrency limiter (tokio Semaphore).
        tokio::spawn(async move {
            // RAII Guard: Guarantee slug eviction exactly once the task finishes or panics!
            struct DropGuard(String);
            impl Drop for DropGuard {
                fn drop(&mut self) {
                    IN_FLIGHT.remove(&self.0);
                }
            }
            let _guard = DropGuard(slug_owned.clone());

            let _permit = crate::core::scraping::limiter::fetch_limiter()
                .acquire()
                .await;
            let result = perform_fetch(&slug_owned).await;

            // Map the fetch error to String for broadcast (it is not Clone).
            // FetchResult is Clone.
            let broadcast_result = match &result {
                Ok(res) => Ok(res.clone()),
                Err(e) => Err(e.to_string()),
            };

            // Broadcast result to all waiting subscribers
            let _ = tx.send(broadcast_result);
        });
    } else {
        drop(tx);
    }

    // 3. Wait for result (Leader or Follower)
    match rx.recv().await {
        Ok(Ok(res)) => Ok(res),
        Ok(Err(e_str)) => Err(ScrapingError::Http(e_str)),
        Err(e) => {
            warn!("[Coalesce] Receive mismatch for {}: {:?}", slug, e);
            Err(ScrapingError::Http("Request coalescing error".to_string()))
        }
    }
}

/// Decode an HTTP response body (including headerless gzip payloads) into `FetchResult`.
async fn read_http_response(
    res: reqwest::Response,
    slug: &str,
) -> Result<FetchResult, ScrapingError> {
    let status = res.status();
    let final_url = Some(res.url().to_string());
    if !status.is_success() {
        return Err(ScrapingError::Http(format!(
            "Fetch failed with status {status} for {slug}"
        )));
    }

    let content_type = res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    let bytes = res
        .bytes()
        .await
        .map_err(|e| ScrapingError::Http(format!("body read failed: {e}")))?;

    // reqwest decodes `Content-Encoding` itself, so this only catches a body
    // that is gzipped WITHOUT the header...
    let text_data = if bytes.len() > 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let decompressed = crate::core::scraping::compute(move || {
            use flate2::read::GzDecoder;
            use std::io::Read;
            let decoder = GzDecoder::new(&bytes[..]);
            let mut decompressed = Vec::new();
            decoder
                .take(10_000_000)
                .read_to_end(&mut decompressed)
                .map(|_| decompressed)
                .map_err(|e| format!("Decompression failed or exceeded limits: {:?}", e))
        })
        .map_err(|e| ScrapingError::Http(format!("Compute decompression failed: {e}")))?;

        into_utf8(decompressed)
    } else {
        into_utf8(bytes.to_vec())
    };

    if is_internet_baik_block_page(&text_data) {
        return Err(ScrapingError::Http(format!(
            "Blocked by internetbaik for {slug}"
        )));
    }

    Ok(FetchResult {
        data: text_data,
        content_type,
        final_url,
    })
}

/// The actual fetch logic: fastvpnrelay (region SG -> HTTPS proxy), or direct when disabled.
async fn perform_fetch(slug: &str) -> Result<FetchResult, ScrapingError> {
    if fastvpnrelay_enabled() {
        return perform_proxy_chain(slug).await;
    }

    let client = http_client()?.client();
    let res = client
        .get(slug)
        .send()
        .await
        .map_err(|e| ScrapingError::Http(format!("Direct fetch failed for {slug}: {e}")))?;

    let result = read_http_response(res, slug).await?;
    if let Err(e) = set_cached_fetch(slug, &result).await {
        warn!("Failed to cache result for {}: {:?}", slug, e);
    }
    Ok(result)
}

pub async fn fetch_with_proxy_only(slug: &str) -> Result<FetchResult, ScrapingError> {
    if let Ok(Some(cached)) = get_cached_fetch(slug).await {
        return Ok(cached);
    }

    perform_proxy_chain(slug).await
}

async fn perform_proxy_chain(slug: &str) -> Result<FetchResult, ScrapingError> {
    match fetch_via_fastvpnrelay(slug).await {
        Ok(res) => {
            if let Err(e) = set_cached_fetch(slug, &res).await {
                warn!("Failed to cache relay result for {}: {:?}", slug, e);
            }
            Ok(res)
        }
        Err(e) => {
            error!("[ProxyChain] fastvpnrelay failed for {}: {:?}", slug, e);
            Err(e)
        }
    }
}

/// Fetch via fastvpnrelay: try per-request region egress (`POST /api/region`
/// pinned to `FASTVPNRELAY_REGION`, default `SG`), then fall back to the
/// fastvpnrelay HTTPS proxy (`FASTVPNRELAY_PROXY_URL`).
async fn fetch_via_fastvpnrelay(slug: &str) -> Result<FetchResult, ScrapingError> {
    match fetch_via_region_api(slug).await {
        Ok(result) => Ok(result),
        Err(region_err) => {
            debug!(
                "[fastvpnrelay] /api/region unavailable for {} ({}); falling back to HTTPS proxy",
                slug, region_err
            );
            fetch_via_https_proxy(slug).await.map_err(|proxy_err| {
                ScrapingError::Http(format!(
                    "fastvpnrelay failed (region api: {region_err}; https proxy: {proxy_err})"
                ))
            })
        }
    }
}

async fn fetch_via_region_api(slug: &str) -> Result<FetchResult, ScrapingError> {
    let parsed = reqwest::Url::parse(slug)
        .map_err(|e| ScrapingError::Http(format!("invalid URL '{slug}': {e}")))?;
    let region = fastvpnrelay_region();
    let payload = build_region_request_payload(&region, &parsed)
        .ok_or_else(|| ScrapingError::Http(format!("missing host/port in URL '{slug}'")))?;

    let endpoint = format!("{}/api/region", fastvpnrelay_api_url());
    let mut req = http_client()?.client().post(&endpoint).json(&payload);
    if let Some(token) = fastvpnrelay_token() {
        req = req.bearer_auth(token);
    }

    let res = req
        .send()
        .await
        .map_err(|e| ScrapingError::Http(format!("region API transport error: {e}")))?;

    if !res.status().is_success() {
        return Err(ScrapingError::Http(format!(
            "region API returned HTTP {}",
            res.status()
        )));
    }

    let parsed_res: RegionApiResponse = res
        .json()
        .await
        .map_err(|e| ScrapingError::Http(format!("invalid region API JSON: {e}")))?;

    if !parsed_res.ok {
        return Err(ScrapingError::Http(
            parsed_res
                .error
                .unwrap_or_else(|| "region API returned ok=false".to_string()),
        ));
    }

    if !(200..300).contains(&parsed_res.status) {
        return Err(ScrapingError::Http(format!(
            "region API origin returned status {}",
            parsed_res.status
        )));
    }

    if is_internet_baik_block_page(&parsed_res.body) {
        return Err(ScrapingError::Http(format!(
            "Blocked by internetbaik via region {region} for {slug}"
        )));
    }

    debug!(
        "[fastvpnrelay] Fetched {} via /api/region (region={})",
        slug, region
    );
    Ok(FetchResult {
        data: parsed_res.body,
        content_type: None,
        final_url: Some(slug.to_string()),
    })
}

async fn fetch_via_https_proxy(slug: &str) -> Result<FetchResult, ScrapingError> {
    let client = fastvpnrelay_proxy_client()?.client();
    let res = client
        .get(slug)
        .send()
        .await
        .map_err(|e| ScrapingError::Http(format!("HTTPS proxy transport error: {e}")))?;

    let result = read_http_response(res, slug).await?;
    debug!("[fastvpnrelay] Fetched {} via HTTPS proxy", slug);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_payload_preserves_host_port_and_query() -> Result<(), Box<dyn std::error::Error>> {
        let url = reqwest::Url::parse("https://otakudesu.host/search/naruto/?page=2")?;
        let payload = build_region_request_payload(DEFAULT_FASTVPNRELAY_REGION, &url)
            .ok_or_else(|| std::io::Error::other("expected payload"))?;

        assert_eq!(payload.region, "SG");
        assert_eq!(payload.target, "otakudesu.host");
        assert_eq!(payload.port, 443);
        assert_eq!(payload.method, "GET");
        assert_eq!(payload.path, "/search/naruto/?page=2");
        Ok(())
    }

    #[test]
    fn fetch_result_deserializes_legacy_entries_without_final_url()
    -> Result<(), Box<dyn std::error::Error>> {
        let legacy = r#"{"data":"<html></html>","content_type":"text/html"}"#;
        let parsed: FetchResult = serde_json::from_str(legacy)?;
        assert_eq!(parsed.data, "<html></html>");
        assert_eq!(parsed.content_type.as_deref(), Some("text/html"));
        assert_eq!(parsed.final_url, None);
        Ok(())
    }
}
