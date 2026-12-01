//! Live Redis contracts. Run against an isolated test server with REDIS_URL and
//! SCRAPER_TEST_REDIS_URL set to the same URL; never a production database.

use std::time::Duration;

use scraper_service::config::AppConfig;
use scraper_service::core::redis_backend;
use scraper_service::core::redis_cache::Cache;
use scraper_service::core::redis_connection::{RedisConnection, get_redis_conn};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn test_url() -> Result<String, Box<dyn std::error::Error>> {
    let url = std::env::var("SCRAPER_TEST_REDIS_URL")?;
    assert!(
        AppConfig::load()?.redis_url == url,
        "REDIS_URL must match the isolated test URL"
    );
    Ok(url)
}

#[tokio::test]
#[ignore = "requires an isolated Redis server and explicit test URLs"]
async fn byte_and_typed_caches_preserve_values_expiry_and_invalidation() -> TestResult {
    let _ = test_url()?;
    let key = format!("scraper:test:{}", uuid::Uuid::new_v4());
    let value = vec![0, 255, b'a'];
    redis_backend::set(&key, value.clone(), Some(Duration::from_millis(1500))).await?;
    assert_eq!(redis_backend::get(&key).await?, Some(value.clone()));

    let mut conn = get_redis_conn().await?;
    let remaining: i64 = redis::cmd("PTTL").arg(&key).query_async(&mut conn).await?;
    assert!((1..=1500).contains(&remaining), "PTTL was {remaining}");

    redis_backend::set(&key, value.clone(), None).await?;
    let remaining: i64 = redis::cmd("PTTL").arg(&key).query_async(&mut conn).await?;
    assert_eq!(remaining, -1);
    assert!(
        redis_backend::set(&key, vec![], Some(Duration::ZERO))
            .await
            .is_err()
    );
    assert_eq!(redis_backend::get(&key).await?, Some(value));
    redis_backend::invalidate(&key).await?;
    assert!(redis_backend::get(&key).await?.is_none());

    redis_backend::set(&key, b"expires".to_vec(), Some(Duration::from_millis(50))).await?;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(redis_backend::get(&key).await?.is_none());

    let cache = Cache::new();
    let value = serde_json::json!({"items": [1, 2, 3]});
    cache.set_with_ttl(&key, &value, 60).await?;
    assert_eq!(
        cache.get::<serde_json::Value>(&key).await,
        Some(value.clone())
    );
    let bytes = redis_backend::get(&key)
        .await?
        .ok_or("missing Redis value")?;
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes)?, value);
    cache.delete(&key).await?;
    assert!(redis_backend::get(&key).await?.is_none());
    // Exercise the global cache and status connection on the same runtime.
    dashboard_persistence_preserves_hashes_and_idempotent_flushes().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires an isolated Redis server with CLIENT KILL permission"]
async fn shared_manager_recovers_after_the_server_drops_its_connection() -> TestResult {
    let source = RedisConnection::new(&test_url()?)?;
    let mut conn = source.get().await?;
    let original_id: u64 = redis::cmd("CLIENT")
        .arg("ID")
        .query_async(&mut conn)
        .await?;

    let client = redis::Client::open(test_url()?)?;
    let mut admin = client.get_multiplexed_async_connection().await?;
    let killed: u64 = redis::cmd("CLIENT")
        .arg("KILL")
        .arg("ID")
        .arg(original_id)
        .query_async(&mut admin)
        .await?;
    assert_eq!(killed, 1);

    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let ping: redis::RedisResult<String> = redis::cmd("PING").query_async(&mut conn).await;
            if ping.as_deref() == Ok("PONG") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await?;
    let mut shared = source.get().await?;
    let reconnected_id: u64 = redis::cmd("CLIENT")
        .arg("ID")
        .query_async(&mut shared)
        .await?;
    assert_ne!(reconnected_id, original_id);
    Ok(())
}

#[tokio::test]
#[ignore = "requires an isolated Redis server and explicit test URLs"]
async fn failed_initialization_can_retry_when_redis_becomes_available() -> TestResult {
    let upstream = url::Url::parse(&test_url()?)?;
    let host = upstream.host_str().ok_or("missing Redis host")?.to_string();
    let port = upstream.port().unwrap_or(6379);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let mut proxy_url = upstream.clone();
    proxy_url.set_host(Some("127.0.0.1"))?;
    proxy_url
        .set_port(Some(listener.local_addr()?.port()))
        .map_err(|_| "invalid proxy port")?;
    let source = RedisConnection::new(proxy_url.as_str())?;

    // Refuse the first handshake, then forward later attempts to real Redis.
    let reject = tokio::spawn(async move {
        let (socket, _) = listener.accept().await?;
        drop(socket);
        Ok::<_, std::io::Error>(listener)
    });
    assert!(source.get().await.is_err());
    let listener = reject.await??;
    let proxy = tokio::spawn(async move {
        let mut handlers = tokio::task::JoinSet::new();
        while let Ok((mut downstream, _)) = listener.accept().await {
            let host = host.clone();
            handlers.spawn(async move {
                let mut upstream = tokio::net::TcpStream::connect((host.as_str(), port)).await?;
                tokio::io::copy_bidirectional(&mut downstream, &mut upstream).await?;
                Ok::<_, std::io::Error>(())
            });
        }
    });
    let result = async {
        let mut conn = source.get().await?;
        let ping: String = redis::cmd("PING").query_async(&mut conn).await?;
        assert_eq!(ping, "PONG");
        Ok::<_, Box<dyn std::error::Error>>(())
    }
    .await;
    proxy.abort();
    result
}

async fn dashboard_persistence_preserves_hashes_and_idempotent_flushes() -> TestResult {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use scraper_service::core::router::build_router;
    use scraper_service::observability::status_store;
    use tower::ServiceExt;

    let _ = test_url()?;
    let response = build_router()
        .oneshot(Request::builder().uri("/health").body(Body::empty())?)
        .await?;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(status_store::flush_now().await? >= 1);
    let rows = status_store::load_endpoints()
        .await
        .ok_or("missing stored endpoints")?;
    let first = rows
        .get("GET /health")
        .ok_or("health counter was not stored")?;
    assert_eq!(first.requests, 1);
    assert_eq!(first.ok, 1);
    assert_eq!(first.last_status, 200);
    let meta = status_store::load_meta()
        .await
        .ok_or("missing stored metadata")?;
    assert_eq!(meta.version, env!("CARGO_PKG_VERSION"));

    assert_eq!(status_store::flush_now().await?, 0);
    let rows = status_store::load_endpoints()
        .await
        .ok_or("missing endpoints after retry")?;
    assert_eq!(
        rows.get("GET /health").map(|row| row.requests),
        Some(first.requests)
    );

    let mut conn = get_redis_conn().await?;
    let _: u64 = redis::cmd("DEL")
        .arg("scraper:status:endpoint:GET /health")
        .arg("scraper:status:meta")
        .query_async(&mut conn)
        .await?;
    Ok(())
}
