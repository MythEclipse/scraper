use std::net::IpAddr;

use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT};
use url::{Host, Url};

use crate::core::text::contains_ignore_ascii_case;

/// Returns `true` when `ip` points to loopback, private, link-local,
/// unspecified, multicast, or documentation/reserved internal address space.
pub fn is_non_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_unspecified()
                || octets[0] == 0
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_non_public_ip(IpAddr::V4(mapped));
            }
            let first = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
        }
    }
}

/// Validates that a user-supplied URL is a safe public `http://` or `https://`
/// URL (explicitly rejecting `file://`, other schemes, CLI-flag-like inputs,
/// `localhost`, and private/loopback/link-local IP literals).
pub fn validate_public_http_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("URL must not be empty".to_string());
    }
    if trimmed.starts_with('-') {
        return Err("URL must not start with '-'".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|e| format!("Invalid URL: {e}"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        scheme => {
            return Err(format!(
                "Disallowed URL scheme '{scheme}': only http and https are allowed"
            ));
        }
    }
    let host = parsed
        .host()
        .ok_or_else(|| "URL must include a valid host".to_string())?;
    match host {
        Host::Domain(domain) => {
            let lower = domain.to_ascii_lowercase();
            if lower == "localhost"
                || lower.ends_with(".localhost")
                || lower.ends_with(".local")
                || lower.ends_with(".internal")
            {
                return Err("Disallowed internal host".to_string());
            }
        }
        Host::Ipv4(v4) => {
            if is_non_public_ip(IpAddr::V4(v4)) {
                return Err("Disallowed non-public IPv4 address".to_string());
            }
        }
        Host::Ipv6(v6) => {
            if is_non_public_ip(IpAddr::V6(v6)) {
                return Err("Disallowed non-public IPv6 address".to_string());
            }
        }
    }
    Ok(parsed)
}

pub fn common_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"));
    headers.insert("Referer", HeaderValue::from_static("https://google.com"));
    headers
}

pub fn is_internet_baik_block_page(content: &str) -> bool {
    // Marker scan is allocation-free: the previous form lowercased the whole
    // body (`content.to_lowercase()`) — a full copy of every fetched page.
    let hit = |marker: &str| contains_ignore_ascii_case(content, marker);

    // Order matters only for cost, not for the result: each marker is its own
    // in-place scan and the chain short-circuits on the first hit.
    if hit("internet sehat")
        || hit("akses di blokir")
        || hit("this site has been blocked")
        || hit("website ini telah diblokir")
    {
        return true;
    }

    // The IndiHome variant is the only marker that needs a second phrase.
    hit("akses ditolak") && hit("indihome")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_block_pages_case_insensitively() {
        assert!(is_internet_baik_block_page("<h1>Internet Sehat</h1>"));
        assert!(is_internet_baik_block_page("THIS SITE HAS BEEN BLOCKED"));
        assert!(is_internet_baik_block_page("akses di blokir oleh provider"));
        assert!(is_internet_baik_block_page(
            "Akses Ditolak — IndiHome memblokir situs ini"
        ));
    }

    #[test]
    fn ignores_normal_pages_and_partial_markers() {
        assert!(!is_internet_baik_block_page(
            "<html><body>anime list</body></html>"
        ));
        // "akses ditolak" without indihome is not the block page.
        assert!(!is_internet_baik_block_page(
            "akses ditolak oleh admin forum"
        ));
        // A marker longer than the haystack must not panic.
        assert!(!is_internet_baik_block_page("x"));
        assert!(!is_internet_baik_block_page(""));
    }

    #[test]
    fn validate_public_http_url_rejects_file_and_non_http_schemes() {
        for bad in [
            "file:///etc/passwd",
            "FILE:///etc/shadow",
            "file://localhost/etc/hosts",
            "ftp://example.com/file",
            "gopher://127.0.0.1:6379/_INFO",
            "data:text/html,<script>alert(1)</script>",
            "javascript:alert(1)",
            "-exec",
            "--config=/tmp/evil",
            "",
        ] {
            assert!(
                validate_public_http_url(bad).is_err(),
                "expected rejection for {bad}"
            );
        }
    }

    #[test]
    fn validate_public_http_url_rejects_internal_hosts_and_ips() {
        for bad in [
            "http://localhost/health",
            "https://sub.localhost/",
            "http://service.internal/",
            "http://printer.local/",
            "http://127.0.0.1:4091/health",
            "http://10.0.0.1/admin",
            "http://172.16.0.1/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data/",
            "http://0.0.0.0/",
            "http://100.64.0.1/",
            "http://[::1]:4091/",
            "http://[fc00::1]/",
            "http://[fe80::1]/",
            "http://[::ffff:127.0.0.1]/",
        ] {
            assert!(
                validate_public_http_url(bad).is_err(),
                "expected SSRF rejection for {bad}"
            );
        }
    }

    #[test]
    fn validate_public_http_url_accepts_public_http_and_https() {
        assert!(validate_public_http_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ").is_ok());
        assert!(validate_public_http_url("http://8.8.8.8/").is_ok());
    }
}
