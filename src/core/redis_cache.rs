//! Typed JSON caching with a bounded in-memory L1 and a native Redis backend.
//!
//! Keeps the typed JSON surface (`get`, `set_with_ttl`) and the CachePort
//! primitives independent of Redis connection management.

use dashmap::DashMap;
use serde::{Serialize, de::DeserializeOwned};
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use tracing::debug;

use super::redis_backend;

/// Default cache TTL in seconds (5 minutes).
pub const DEFAULT_CACHE_TTL: u64 = 300;

/// In-process L1 in front of Redis.
///
/// A repeat hit reads bytes from memory instead of making a Redis round trip.
/// Bounded at 4096 entries so a scrape of thousands of distinct slugs cannot
/// grow the map without limit.
static L1: LazyLock<DashMap<String, (Vec<u8>, Instant)>> = LazyLock::new(DashMap::new);

/// Longest a value may be served from process memory.
///
/// The effective L1 TTL is always `min(caller_ttl, L1_TTL_CAP)`, so the L1 can
/// only ever expire a value *sooner* than Redis would have dropped it.
const L1_TTL_CAP: Duration = Duration::from_secs(10);
const L1_MAX_ENTRIES: usize = 4096;

async fn l1_get(key: &str) -> Option<Vec<u8>> {
    let now = Instant::now();
    if let Some(entry) = L1.get(key) {
        let (bytes, expires_at) = entry.value();
        if *expires_at > now {
            return Some(bytes.clone());
        }
    }
    L1.remove(key);
    None
}

/// Mirror a value into L1 with the caller's TTL capped at [`L1_TTL_CAP`].
async fn l1_set(key: &str, value: Vec<u8>, ttl_secs: u64) {
    if ttl_secs == 0 {
        return;
    }
    let ttl = Duration::from_secs(ttl_secs).min(L1_TTL_CAP);
    if L1.len() >= L1_MAX_ENTRIES && !L1.contains_key(key) {
        // Evict an arbitrary expired/oldest entry to keep memory bounded.
        if let Some(candidate) = L1.iter().next().map(|entry| entry.key().clone()) {
            L1.remove(&candidate);
        }
    }
    L1.insert(key.to_string(), (value, Instant::now() + ttl));
}

/// Forget a key in L1 as well as Redis.
async fn l1_invalidate(key: &str) {
    L1.remove(key);
}

/// Typed JSON cache helper over the shared native Redis connection manager.
///
/// The helper is stateless: the byte backend obtains a multiplexed handle to
/// the process-wide connection manager for every operation.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cache;

impl Cache {
    pub const fn new() -> Self {
        Self
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        if let Some(bytes) = l1_get(key).await {
            if let Ok(value) = serde_json::from_slice(&bytes) {
                return Some(value);
            }
            // Undecodable L1 entry (schema change after a deploy): drop it and
            // fall through to Redis rather than serving a stale shape.
            l1_invalidate(key).await;
        }

        match redis_backend::get(key).await {
            Ok(Some(bytes)) => {
                // Backfill L1 with the existing capped TTL policy.
                l1_set(key, bytes.clone(), L1_TTL_CAP.as_secs()).await;
                serde_json::from_slice(&bytes).ok()
            }
            Ok(None) => None,
            Err(e) => {
                debug!("Cache: unavailable for {}: {}", key, e);
                None
            }
        }
    }

    pub async fn mget<T: DeserializeOwned>(&self, keys: &[String]) -> Vec<Option<T>> {
        if keys.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(keys.len());
        for k in keys {
            out.push(self.get::<T>(k).await);
        }
        out
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<(), String> {
        self.set_with_ttl(key, value, DEFAULT_CACHE_TTL).await
    }

    pub async fn set_with_ttl<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_secs: u64,
    ) -> Result<(), String> {
        let json = serde_json::to_vec(value).map_err(|e| e.to_string())?;
        // L1 first: it cannot fail, and it is what the next request will hit.
        l1_set(key, json.clone(), ttl_secs).await;
        let ttl = std::time::Duration::from_secs(ttl_secs);
        redis_backend::set(key, json, Some(ttl))
            .await
            .map_err(|e| e.to_string())?;
        debug!("Cache: set key {} with TTL {}s", key, ttl_secs);
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<(), String> {
        l1_invalidate(key).await;
        redis_backend::invalidate(key)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn exists(&self, key: &str) -> bool {
        self.get::<serde_json::Value>(key).await.is_some()
    }
}

/// Create a cache key with prefix.
pub fn cache_key(prefix: &str, id: &str) -> String {
    format!("{}:{}", prefix, id)
}

impl crate::core::cache::CachePort for Cache {
    async fn get_cached(&self, key: &str) -> Option<String> {
        if let Some(bytes) = l1_get(key).await {
            match String::from_utf8(bytes) {
                Ok(text) => return Some(text),
                Err(err) => {
                    // Undecodable L1 entry: drop it and fall through to Redis,
                    // which may still hold a value written by another instance.
                    l1_invalidate(key).await;
                    debug!("Cache: L1 entry for {} was not UTF-8: {}", key, err);
                }
            }
        }

        match redis_backend::get(key).await {
            Ok(Some(bytes)) => {
                // Backfill L1 with the capped TTL, then hand the original
                // buffer to the caller.
                l1_set(key, bytes.clone(), L1_TTL_CAP.as_secs()).await;
                Some(String::from_utf8_lossy(&bytes).into_owned())
            }
            Ok(None) => None,
            Err(e) => {
                debug!("Cache: get error for {}: {}", key, e);
                None
            }
        }
    }

    async fn set_cached(&self, key: &str, value: String, ttl_secs: u64) -> Result<(), String> {
        l1_set(key, value.clone().into_bytes(), ttl_secs).await;
        let ttl = std::time::Duration::from_secs(ttl_secs);
        redis_backend::set(key, value.into_bytes(), Some(ttl))
            .await
            .map_err(|e| e.to_string())?;
        debug!("Cache: set key {} with TTL {}s", key, ttl_secs);
        Ok(())
    }
}
