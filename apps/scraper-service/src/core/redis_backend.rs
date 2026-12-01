//! Byte cache commands using the service's native Redis connection manager.
//!
//! The memory cache and CachePort remain independent of the Redis driver, so
//! their dependency versions do not constrain which Redis release is usable.

use std::time::Duration;

use mytheclipse_cache::CacheError;
use redis::AsyncCommands;
use redis::aio::ConnectionManager;

use super::redis_connection::get_redis_conn;

async fn connection() -> Result<ConnectionManager, CacheError> {
    get_redis_conn().await.map_err(CacheError::Io)
}

fn map_error(error: redis::RedisError) -> CacheError {
    CacheError::Io(error.to_string())
}

pub async fn get(key: &str) -> Result<Option<Vec<u8>>, CacheError> {
    connection().await?.get(key).await.map_err(map_error)
}

pub async fn set(key: &str, value: Vec<u8>, ttl: Option<Duration>) -> Result<(), CacheError> {
    // Validate before connecting so invalid TTLs never reach the server.
    let ttl = ttl.map(ttl_millis).transpose()?;
    let mut conn = connection().await?;
    match ttl {
        Some(ms) => conn.pset_ex(key, value, ms).await,
        None => conn.set(key, value).await,
    }
    .map_err(map_error)
}

pub async fn invalidate(key: &str) -> Result<(), CacheError> {
    let _: u64 = connection().await?.del(key).await.map_err(map_error)?;
    Ok(())
}

fn ttl_millis(ttl: Duration) -> Result<u64, CacheError> {
    match u64::try_from(ttl.as_millis()) {
        Ok(0) => Err(CacheError::Key(
            "ttl of 0ms not allowed — pass None to store permanently".into(),
        )),
        Ok(ms) => Ok(ms),
        Err(_) => Err(CacheError::Key(
            "ttl exceeds Redis millisecond range".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ttl_preserves_milliseconds_and_rejects_invalid_values() {
        assert_eq!(ttl_millis(Duration::from_millis(1500)), Ok(1500));
        assert!(ttl_millis(Duration::ZERO).is_err());
        assert!(ttl_millis(Duration::from_nanos(1)).is_err());
        assert!(ttl_millis(Duration::MAX).is_err());
    }
}
