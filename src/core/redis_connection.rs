//! Shared native Redis connection manager, without a connection pool.
//!
//! Clones multiplex the same connection. The manager reconnects after I/O
//! failures; failed initial connections are not cached, so a later request can
//! recover. Both initialization and command responses have bounded waits.

use std::sync::LazyLock;
use std::time::Duration;

use redis::Client;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use tokio::sync::OnceCell;
const REDIS_TIMEOUT: Duration = Duration::from_secs(3);

pub struct RedisConnection {
    client: Client,
    manager: OnceCell<ConnectionManager>,
}

impl RedisConnection {
    /// Parse configuration without opening a socket or blocking the runtime.
    pub fn new(url: &str) -> Result<Self, String> {
        Ok(Self {
            client: Client::open(url).map_err(|e| format!("Invalid Redis configuration: {e}"))?,
            manager: OnceCell::new(),
        })
    }

    /// Borrow the shared manager through a cheap multiplexed handle.
    ///
    /// The deadline includes waiting for another task's initialization. A
    /// failure leaves the cell empty rather than permanently disabling Redis.
    pub async fn get(&self) -> Result<ConnectionManager, String> {
        let initialize = self.manager.get_or_try_init(|| async {
            let config = ConnectionManagerConfig::new()
                .set_number_of_retries(0)
                .set_connection_timeout(Some(REDIS_TIMEOUT))
                .set_response_timeout(Some(REDIS_TIMEOUT));
            ConnectionManager::new_with_config(self.client.clone(), config)
                .await
                .map_err(|e| format!("Redis connection failed: {e}"))
        });
        tokio::time::timeout(REDIS_TIMEOUT, initialize)
            .await
            .map_err(|_| format!("Redis connection timed out after {REDIS_TIMEOUT:?}"))?
            .cloned()
    }
}

/// Read the configured Redis URL, accepting the legacy flat `REDIS_URL` and
/// Laravel's `APP_REDIS_URL` spellings.
fn configured_redis_url() -> String {
    std::env::var("REDIS_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .or_else(|| {
            std::env::var("APP__REDIS_URL")
                .ok()
                .filter(|value| !value.is_empty())
        })
        .or_else(|| {
            std::env::var("APP_REDIS_URL")
                .ok()
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_default()
}

static REDIS: LazyLock<Result<RedisConnection, String>> = LazyLock::new(|| {
    let redis_url = configured_redis_url();
    if !redis_url.is_empty() {
        return RedisConnection::new(&redis_url);
    }
    let host = std::env::var("REDIS_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("REDIS_PORT").unwrap_or_else(|_| "6379".into());
    let password = std::env::var("REDIS_PASSWORD").unwrap_or_default();
    let mut url = url::Url::parse(&format!("redis://{host}:{port}"))
        .map_err(|e| format!("Invalid Redis address: {e}"))?;
    if !password.is_empty() {
        url.set_password(Some(&password))
            .map_err(|_| "Invalid Redis password configuration".to_string())?;
    }
    RedisConnection::new(url.as_str())
});

pub async fn get_redis_conn() -> Result<ConnectionManager, String> {
    REDIS.as_ref().map_err(Clone::clone)?.get().await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exercise the production connection path on a single-thread runtime: a
    /// silent handshake must yield to the timeout instead of blocking startup.
    #[tokio::test(flavor = "current_thread")]
    async fn a_silent_redis_cannot_block_initialization() -> Result<(), Box<dyn std::error::Error>>
    {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let source = RedisConnection::new(&format!("redis://{}", listener.local_addr()?))?;
        let server = tokio::spawn(async move {
            let mut sockets = Vec::new();
            while let Ok((socket, _)) = listener.accept().await {
                sockets.push(socket);
            }
        });
        let result =
            tokio::time::timeout(REDIS_TIMEOUT + Duration::from_secs(1), source.get()).await;
        server.abort();
        assert!(result?.is_err(), "a silent Redis must not connect");
        assert!(
            source.manager.get().is_none(),
            "failed initialization was cached"
        );
        Ok(())
    }
}
