//! Infrastructure — Image generation endpoints (brat).
//!
//! Ported from Shirokami-API `scraper/image/brat.js`.
//! brat v2 uses the external brat.siputzx.my.id API (returns image bytes).

use crate::core::http_client::http_client;
use reqwest::header::USER_AGENT;

const BRAT_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0 Safari/537.36";

fn urlencode(s: &str) -> String {
    s.replace('%', "%25")
        .replace('&', "%26")
        .replace('?', "%3F")
}

/// Fetch a brat image (static) for the given text.
pub async fn fetch_brat(text: &str) -> Result<Vec<u8>, String> {
    let url = format!("https://brat.siputzx.my.id/image?text={}", urlencode(text));
    fetch_bytes(&url).await
}

/// Fetch an animated brat GIF for the given text.
pub async fn fetch_brat_animated(text: &str) -> Result<Vec<u8>, String> {
    let url = format!("https://brat.siputzx.my.id/gif?text={}", urlencode(text));
    fetch_bytes(&url).await
}

async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = http_client()
        .map_err(|error| error.to_string())?
        .client()
        .get(url)
        .header(USER_AGENT, BRAT_UA)
        .header("X-Forwarded-For", "104.28.209.35")
        .header("X-Real-IP", "104.28.209.35")
        .send()
        .await
        .map_err(|e| format!("HTTP: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|e| format!("Body: {}", e))
}
