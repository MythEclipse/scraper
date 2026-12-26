//! Laravel Rust application configuration.

use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{
    HandleInertiaRequests, example_middleware, security_headers_middleware,
};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Environment-driven configuration section for the scraper's own settings.
#[derive(Debug, Clone, laravel::config::Section)]
pub struct Scraper {
    /// Environment label shown on the dashboard (`APP_ENVIRONMENT` or
    /// `RUN_MODE`).
    #[env("APP_ENVIRONMENT", default = "development")]
    pub environment: String,
    /// How long a stored observation stays authoritative, in seconds.
    #[env("STATUS_STALE_AFTER_SECS", seconds, default = 3600)]
    pub status_stale_after: std::time::Duration,
    /// Extra directory that may contain `scrape_media.py`.
    #[env("SCRAPER_SCRIPT_DIR")]
    pub script_dir: Option<String>,
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .routes(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests))
                        .append(example_middleware);
                })
                .trust_proxies(["127.0.0.1", "::1"])
                // Public API served behind a reverse proxy under any host name.
                .trust_hosts(["*"])
                .append(laravel::http::layer(
                    tower_http::compression::CompressionLayer::new(),
                ))
                .append(security_headers_middleware);
        })
        .booted(|_app| async {
            crate::observability::telemetry::init();
            crate::observability::status_store::hydrate().await;
            Ok(())
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(
                    std::time::Duration::from_secs(1),
                    crate::observability::status_store::flush_tick,
                )
                .name("status-store-flush")
                .when(|host| host.is_server())
                .run_on_shutdown();
        })
}

pub fn create() -> Application {
    configure().create()
}

/// Read the configured environment label (used by the dashboard snapshot).
pub fn environment_label() -> String {
    std::env::var("APP_ENVIRONMENT")
        .or_else(|_| std::env::var("APP__ENVIRONMENT"))
        .or_else(|_| std::env::var("RUN_MODE"))
        .unwrap_or_else(|_| "development".to_string())
}

/// Read the configured staleness window in milliseconds.
pub fn stale_after_ms() -> u64 {
    std::env::var("STATUS_STALE_AFTER_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|secs| *secs > 0)
        .unwrap_or(3600)
        * 1000
}
