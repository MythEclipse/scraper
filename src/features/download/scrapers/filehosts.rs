//! //! Direct-link extractors for file hosts: MEGA, MediaFire, Google Drive,
//! PixelDrain.

use std::borrow::Cow;
use std::time::Duration;

use reqwest::header::HeaderMap;
use reqwest::header::HeaderValue;
use reqwest::header::USER_AGENT;

use crate::core::error::ScrapingError;
use crate::core::http::validate_public_http_url;
use crate::core::http_client::http_client;
use crate::features::download::model::{DownloadResult, MediaItem, MediaType};

use super::patterns::{H1, MEDIAFIRE_DOWNLOAD_LINK, MEDIAFIRE_ID_PARAM, MEGA_FILE_ID};
use super::shared::format_filesize;
use aes::cipher::BlockCipherDecrypt;
use base64::Engine;

/// MEGA.nz — requires AES-128-CBC decryption of the file attributes.
/// Ported from Shirokami's `mega.js` crypto logic.
pub async fn fetch_mega(url: &str) -> Result<DownloadResult, ScrapingError> {
    let decoded_url = urlencoding::decode(url)
        .unwrap_or(Cow::Borrowed(url))
        .into_owned();

    let file_id = MEGA_FILE_ID
        .get()?
        .captures(&decoded_url)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string());

    let file_id = file_id.ok_or_else(|| ScrapingError::Http("Not found".to_string()))?;

    let parts: Vec<&str> = decoded_url.splitn(2, '#').collect();
    let file_key = parts.get(1).copied().unwrap_or("");

    if file_key.is_empty() || file_key.len() != 43 {
        let msg = if file_key.is_empty() {
            "File key tidak ditemukan"
        } else if file_key.len() < 43 {
            "Not enough character"
        } else {
            "Too many character"
        };
        return Err(ScrapingError::Http(msg.to_string()));
    }

    let client = http_client()?;
    let headers = {
        let mut h = HeaderMap::new();
        h.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0"));
        h.insert("origin", HeaderValue::from_static("https://mega.nz"));
        h.insert("referer", HeaderValue::from_static("https://mega.nz"));
        h
    };

    let payload = serde_json::json!([{ "a": "g", "g": 1, "p": file_id }]);

    // Retry loop (3 attempts)
    let mut data = None;
    for attempt in 0..3 {
        match client
            .client()
            .post("https://g.api.mega.co.nz/cs")
            .headers(headers.clone())
            .json(&payload)
            .timeout(Duration::from_secs(10))
            .send()
            .await
        {
            Ok(resp) => {
                data = Some(
                    resp.json::<Vec<serde_json::Value>>()
                        .await
                        .unwrap_or_default(),
                );
                break;
            }
            Err(_) if attempt < 2 => continue,
            Err(e) => {
                return Ok(DownloadResult::error(e.to_string()));
            }
        }
    }

    let data = data.unwrap_or_default();
    let first = data.first().unwrap_or(&serde_json::Value::Null);

    let mut attrs = None;
    if let Some(at) = first.get("at")
        && let Some(dec) = decrypt_mega_attr(at.as_str().unwrap_or(""), file_key)
    {
        attrs = Some(dec);
    }

    let mut result = DownloadResult::success(
        attrs
            .as_ref()
            .and_then(|a| a.get("n").and_then(|v| v.as_str()).map(|s| s.to_string())),
    );
    result.provider = Some("mega".to_string());
    result.title = attrs
        .as_ref()
        .and_then(|a| a.get("n").and_then(|v| v.as_str()).map(|s| s.to_string()));

    result.media.push(MediaItem {
        url: first
            .get("g")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        quality: None,
        file_type: Some(MediaType::File),
        extension: None,
        thumbnail: None,
        file_size: first.get("s").and_then(|v| v.as_u64()).map(format_filesize),
        size_bytes: first.get("s").and_then(|v| v.as_u64()),
        frame_width: None,
        frame_height: None,
        note: None,
    });

    Ok(result)
}

/// MEGA attribute decryption — AES-128-CBC with the derived key.
fn decrypt_mega_attr(enc: &str, file_key: &str) -> Option<serde_json::Value> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as BASE64;

    let fixed_key = fix_base64_key(file_key);
    let key_buffer = BASE64.decode(&fixed_key).ok()?;
    if key_buffer.len() < 32 {
        return None;
    }

    // Derive 16-byte key from 32-byte file key
    let key_ints: Vec<u32> = (0..8)
        .map(|i| {
            u32::from_le_bytes([
                key_buffer[i * 4],
                key_buffer[i * 4 + 1],
                key_buffer[i * 4 + 2],
                key_buffer[i * 4 + 3],
            ])
        })
        .collect();

    let key_out: [u8; 16] = {
        let ints = [
            key_ints[0] ^ key_ints[4],
            key_ints[1] ^ key_ints[5],
            key_ints[2] ^ key_ints[6],
            key_ints[3] ^ key_ints[7],
        ];
        let mut buf = [0u8; 16];
        for (i, &val) in ints.iter().enumerate() {
            buf[i * 4..(i + 1) * 4].copy_from_slice(&val.to_le_bytes());
        }
        buf
    };

    let iv = [0u8; 16];
    decrypt_aes_128_cbc(&key_out, &iv, enc)
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
}

fn fix_base64_key(s: &str) -> String {
    let rem = s.len() % 4;
    if rem > 0 {
        format!("{}{}", s, "=".repeat(4 - rem))
    } else {
        s.to_string()
    }
}

fn decrypt_aes_128_cbc(key: &[u8], _iv: &[u8], enc: &str) -> Option<String> {
    use aes::Aes128;
    use aes::cipher::{Array, KeyInit};
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as BASE64;

    let data = BASE64.decode(enc).ok()?;
    let cipher = Aes128::new_from_slice(key).ok()?;

    // MEGA stores the attribute blob as raw AES-128 blocks, so each 16-byte
    // chunk is decrypted in place. The old loop wrapped every single block in
    // `catch_unwind` (two heap-free but still non-trivial guard setups per
    // block) to guard a call that cannot panic for a fixed-size block; the
    // result was copied through a scratch array as well.
    let mut result = Vec::with_capacity(data.len());
    for chunk in data.as_chunks::<16>().0 {
        let mut block = Array::from(*chunk);
        cipher.decrypt_block(&mut block);
        result.extend_from_slice(block.as_slice());
    }

    // One allocation: trim the "MEGA" prefix straight into the owned String.
    let decoded = String::from_utf8_lossy(&result);
    Some(decoded.trim_start_matches("MEGA").to_string())
}

pub async fn fetch_pixeldrain(url: &str) -> Result<DownloadResult, ScrapingError> {
    let safe_url = validate_public_http_url(url)
        .map_err(|e| ScrapingError::Http(format!("Rejected URL: {e}")))?;
    let host = safe_url.host_str().unwrap_or_default().to_ascii_lowercase();
    if host != "pixeldrain.com" && !host.ends_with(".pixeldrain.com") {
        return Err(ScrapingError::Http("Invalid PixelDrain URL".to_string()));
    }
    let segments: Vec<&str> = safe_url
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();
    let file_id = match segments.as_slice() {
        ["u", id, ..] | ["api", "file", id, ..] => *id,
        _ => {
            return Err(ScrapingError::Http(
                "Invalid PixelDrain file URL".to_string(),
            ));
        }
    };

    let client = http_client()?;
    let info_url = format!(
        "https://pixeldrain.com/api/file/{}/info",
        urlencoding::encode(file_id)
    );
    let resp = client
        .client()
        .get(&info_url)
        .header(
            USER_AGENT,
            "scraper-api/1.0 (+https://scraper.asepharyana.my.id)",
        )
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|e| ScrapingError::Http(format!("PixelDrain fetch failed: {}", e)))?;
    if !resp.status().is_success() {
        return Err(ScrapingError::Http(format!(
            "PixelDrain returned HTTP {}",
            resp.status()
        )));
    }
    let file_data: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ScrapingError::Http(format!("PixelDrain JSON parse failed: {}", e)))?;

    let resolved_id = file_data["id"].as_str().unwrap_or(file_id);
    let mut result = DownloadResult::success(file_data["name"].as_str().map(|s| s.to_string()));
    result.provider = Some("pixeldrain".to_string());

    let size_bytes = file_data["size"].as_u64();
    result.media.push(MediaItem {
        url: format!("https://pixeldrain.com/api/file/{}?download", resolved_id),
        quality: None,
        file_type: Some(MediaType::File),
        extension: file_data["name"]
            .as_str()
            .and_then(|n| n.rsplit_once('.').map(|(_, ext)| ext.to_string())),
        thumbnail: Some(format!(
            "https://pixeldrain.com/api/file/{}/thumbnail",
            resolved_id
        )),
        file_size: size_bytes.map(format_filesize),
        size_bytes,
        frame_width: None,
        frame_height: None,
        note: file_data["mime_type"].as_str().map(|s| s.to_string()),
    });

    Ok(result)
}

pub async fn fetch_gdrive(url: &str) -> Result<DownloadResult, ScrapingError> {
    let mut result = DownloadResult::error("Invalid Google Drive URL");
    let id_re = MEDIAFIRE_ID_PARAM.get()?;
    if let Some(capture) = id_re.captures(url).and_then(|captures| captures.get(1)) {
        let file_id = capture.as_str();
        let download_url = format!("https://drive.google.com/uc?id={}&export=download", file_id);
        result = DownloadResult::success(None);
        result.provider = Some("gdrive".to_string());
        result.media.push(MediaItem {
            url: download_url,
            quality: None,
            file_type: Some(MediaType::File),
            extension: None,
            thumbnail: None,
            file_size: None,
            size_bytes: None,
            frame_width: None,
            frame_height: None,
            note: None,
        });
    }
    Ok(result)
}

pub async fn fetch_mediafire(url: &str) -> Result<DownloadResult, ScrapingError> {
    let client = http_client()?;
    let response = client
        .client()
        .get(url)
        .header(
            USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )
        .header("accept", "text/html,application/xhtml+xml")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| ScrapingError::Http(format!("MediaFire fetch failed: {}", e)))?;
    if !response.status().is_success() {
        return Err(ScrapingError::Http(format!(
            "MediaFire returned HTTP {}",
            response.status()
        )));
    }
    let html = response
        .text()
        .await
        .map_err(|e| ScrapingError::Http(format!("MediaFire response read failed: {}", e)))?;

    let document = scraper::Html::parse_document(&html);
    let dl_sel = MEDIAFIRE_DOWNLOAD_LINK.get()?;
    let download_url = document
        .select(dl_sel)
        .next()
        .and_then(|el| el.value().attr("href"))
        .map(|s| s.to_string());
    let Some(download_url) = download_url else {
        return Err(ScrapingError::Http(
            "No MediaFire download link found in the response".to_string(),
        ));
    };

    let title = {
        let title_sel = H1.get()?;
        document
            .select(title_sel)
            .next()
            .map(|el| el.text().collect::<String>())
    };

    Ok(DownloadResult {
        title,
        status: crate::features::download::model::DownloadStatus::Success,
        media: vec![MediaItem {
            url: download_url,
            quality: None,
            file_type: Some(MediaType::File),
            extension: None,
            thumbnail: None,
            file_size: None,
            size_bytes: None,
            frame_width: None,
            frame_height: None,
            note: None,
        }],
        provider: Some("mediafire".to_string()),
        author: None,
        thumbnail: None,
        description: None,
        duration: None,
        message: None,
    })
}
