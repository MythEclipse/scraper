//! Snapshot model shared by the dashboard's status and homepage endpoints.
//!
//! Both endpoints render the *same* snapshot: `GET /api/status` serialises it as
//! JSON and `GET /` renders it as HTML. The model, the OpenAPI-derived catalog,
//! and the counters therefore live here as one neutral support module rather
//! than being duplicated into either endpoint plugin.
//!
//! The endpoint catalog is *derived from the OpenAPI document* rather than
//! hard-coded, so a handler that is documented but never called still shows up
//! as `idle`, and a new endpoint appears on the dashboard the moment its plugin
//! file documents it. Live counters come from
//! [`crate::observability::telemetry`].

use std::sync::LazyLock;

use serde::Serialize;

use crate::observability::openapi;
use crate::observability::telemetry::{self, Health, ServiceStats};

/// Same set the telemetry middleware skips, from the one place that defines it.
use crate::observability::telemetry::is_dashboard_path;

// ============================================================================
// Snapshot model
// ============================================================================

/// Everything the page and the JSON endpoint expose.
#[derive(Debug, Clone, Serialize)]
pub struct StatusResponse {
    pub service: ServiceInfo,
    pub stats: ServiceStats,
    /// Worst health across every monitored endpoint.
    pub overall: Health,
    pub counts: HealthCounts,
    pub groups: Vec<EndpointGroup>,
    /// `true` when no endpoint has been called since the process started.
    pub cold_start: bool,
    /// Where the counters live: `redis` (survives restarts) or `memory`.
    pub persistence: &'static str,
    /// Per-second request counts for the trailing minute, oldest first. Drives
    /// the sparkline; dense so a quiet second plots as zero, not as a gap.
    pub throughput: Vec<ThroughputPoint>,
    pub generated_at_ms: u64,
}

/// One second of the trailing-minute throughput window.
#[derive(Debug, Clone, Serialize)]
pub struct ThroughputPoint {
    pub t: u64,
    pub requests: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceInfo {
    pub name: String,
    pub version: String,
    pub environment: String,
    pub uptime_secs: u64,
    pub started_at_ms: u64,
    /// Number of operations in the OpenAPI document.
    pub documented_operations: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct HealthCounts {
    pub total: usize,
    pub ok: usize,
    pub warn: usize,
    pub error: usize,
    pub idle: usize,
    /// Endpoints whose last observation is too old to judge.
    pub stale: usize,
}

impl HealthCounts {
    fn tally(&mut self, health: Health) {
        self.total += 1;
        match health {
            Health::Ok => self.ok += 1,
            Health::Warn => self.warn += 1,
            Health::Error => self.error += 1,
            Health::Idle => self.idle += 1,
            Health::Stale => self.stale += 1,
        }
    }

    /// Worst verdict across every endpoint, for the header badge.
    ///
    /// `stale` deliberately does not escalate: it means "unknown", and an
    /// unknown must not raise the same alarm as a known failure. It only wins
    /// when nothing has been observed at all.
    fn overall(&self) -> Health {
        if self.error > 0 {
            Health::Error
        } else if self.warn > 0 {
            Health::Warn
        } else if self.ok > 0 {
            Health::Ok
        } else if self.stale > 0 {
            Health::Stale
        } else {
            Health::Idle
        }
    }
}

/// Endpoints sharing an OpenAPI tag, in dashboard order.
#[derive(Debug, Clone, Serialize)]
pub struct EndpointGroup {
    pub tag: String,
    pub description: String,
    pub endpoints: Vec<EndpointView>,
}

/// One documented operation plus its live counters.
#[derive(Debug, Clone, Serialize)]
pub struct EndpointView {
    /// `METHOD /route/{template}` — also the telemetry registry key.
    pub key: String,
    pub method: String,
    pub path: String,
    pub summary: String,
    /// Ready-to-call path with path parameters filled in.
    pub sample: String,
    pub health: Health,
    pub requests: u64,
    pub ok: u64,
    pub client_errors: u64,
    pub server_errors: u64,
    pub in_flight: u64,
    pub error_rate: f64,
    pub avg_latency_ms: f64,
    pub max_latency_ms: f64,
    pub last_status: Option<u16>,
    pub last_seen_ms: Option<u64>,
    pub last_error_ms: Option<u64>,
    pub last_error_status: Option<u16>,
}

// ============================================================================
// Catalog, derived from the OpenAPI document
// ============================================================================

struct CatalogEntry {
    tag: String,
    method: &'static str,
    path: String,
    summary: String,
}

/// Dashboard ordering. Anything not listed is appended alphabetically, so a new
/// module still shows up without touching this list.
const TAG_ORDER: [&str; 10] = [
    "anime", "anime2", "komik", "download", "image", "misc", "stalk", "search", "tool", "service",
];

/// Tag → description, taken from the `tags(...)` block of the OpenAPI document.
static TAG_DESCRIPTIONS: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    openapi::combined()
        .tags
        .as_ref()
        .map(|tags| {
            tags.iter()
                .map(|tag| {
                    (
                        tag.name.clone(),
                        tag.description.clone().unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
});

/// Every documented operation, flattened out of the OpenAPI paths map.
static CATALOG: LazyLock<Vec<CatalogEntry>> = LazyLock::new(|| {
    let mut entries = Vec::new();
    for (path, item) in &openapi::combined().paths.paths {
        let operations = [
            ("GET", &item.get),
            ("PUT", &item.put),
            ("POST", &item.post),
            ("DELETE", &item.delete),
            ("PATCH", &item.patch),
        ];
        for (method, operation) in operations {
            let Some(operation) = operation else {
                continue;
            };
            entries.push(CatalogEntry {
                tag: operation
                    .tags
                    .as_ref()
                    .and_then(|tags| tags.first().cloned())
                    .unwrap_or_else(|| "other".to_string()),
                method,
                path: path.clone(),
                summary: operation
                    .summary
                    .clone()
                    .or_else(|| operation.description.clone())
                    .unwrap_or_default(),
            });
        }
    }
    entries
});

/// Fill path and query parameters with verified working sample values.
fn sample_path(path: &str) -> String {
    openapi::sample_url(path)
}

fn view_for(entry: &CatalogEntry) -> EndpointView {
    let key = format!("{} {}", entry.method, entry.path);
    let metrics = telemetry::snapshot_of(&key);

    let health = metrics.as_ref().map(|m| m.health).unwrap_or(Health::Idle);
    EndpointView {
        sample: sample_path(&entry.path),
        key,
        method: entry.method.to_string(),
        path: entry.path.clone(),
        summary: entry.summary.clone(),
        health,
        requests: metrics.as_ref().map_or(0, |m| m.requests),
        ok: metrics.as_ref().map_or(0, |m| m.ok),
        client_errors: metrics.as_ref().map_or(0, |m| m.client_errors),
        server_errors: metrics.as_ref().map_or(0, |m| m.server_errors),
        in_flight: metrics.as_ref().map_or(0, |m| m.in_flight),
        error_rate: metrics.as_ref().map_or(0.0, |m| m.error_rate),
        avg_latency_ms: metrics.as_ref().map_or(0.0, |m| m.avg_latency_ms),
        max_latency_ms: metrics.as_ref().map_or(0.0, |m| m.max_latency_ms),
        last_status: metrics.as_ref().map(|m| m.last_status).filter(|s| *s != 0),
        last_seen_ms: metrics.as_ref().and_then(|m| m.last_seen_ms),
        last_error_ms: metrics.as_ref().and_then(|m| m.last_error_ms),
        last_error_status: metrics.as_ref().and_then(|m| m.last_error_status),
    }
}

/// Build the complete snapshot: catalog + counters, grouped by tag.
pub fn snapshot() -> StatusResponse {
    let mut groups: Vec<EndpointGroup> = Vec::new();
    let mut counts = HealthCounts::default();
    let mut seen_keys: Vec<String> = Vec::with_capacity(CATALOG.len());

    for entry in CATALOG.iter() {
        // The dashboard's own plumbing is not part of the public surface it
        // reports on; listing it would also make it the busiest endpoint.
        if is_dashboard_path(&entry.path) {
            continue;
        }
        let view = view_for(entry);
        seen_keys.push(view.key.clone());

        counts.tally(view.health);

        match groups.iter_mut().find(|group| group.tag == entry.tag) {
            Some(group) => group.endpoints.push(view),
            None => groups.push(EndpointGroup {
                tag: entry.tag.clone(),
                description: tag_description(&entry.tag),
                endpoints: vec![view],
            }),
        }
    }

    // Traffic on routes the document does not describe (a 404 handler hit, or a
    // route added without a `#[utoipa::path]`). Surfaced rather than dropped:
    // silently ignoring them would hide real errors from the monitor.
    let undocumented: Vec<EndpointView> = telemetry::snapshot_all()
        .into_iter()
        .filter(|snap| !seen_keys.iter().any(|key| key == &snap.key))
        .filter(|snap| {
            let path = snap
                .key
                .split_once(' ')
                .map(|(_, path)| path)
                .unwrap_or(&snap.key);
            !is_dashboard_path(path)
        })
        .map(|snap| EndpointView {
            key: snap.key.clone(),
            method: snap.key.split(' ').next().unwrap_or("GET").to_string(),
            path: snap
                .key
                .split_once(' ')
                .map(|(_, path)| path.to_string())
                .unwrap_or_else(|| snap.key.clone()),
            summary: "Not described in the OpenAPI document".to_string(),
            sample: String::new(),
            health: snap.health,
            requests: snap.requests,
            ok: snap.ok,
            client_errors: snap.client_errors,
            server_errors: snap.server_errors,
            in_flight: snap.in_flight,
            error_rate: snap.error_rate,
            avg_latency_ms: snap.avg_latency_ms,
            max_latency_ms: snap.max_latency_ms,
            last_status: Some(snap.last_status).filter(|s| *s != 0),
            last_seen_ms: snap.last_seen_ms,
            last_error_ms: snap.last_error_ms,
            last_error_status: snap.last_error_status,
        })
        .collect();

    if !undocumented.is_empty() {
        for view in &undocumented {
            counts.tally(view.health);
        }
        groups.push(EndpointGroup {
            tag: "other".to_string(),
            description: "Traffic on routes the OpenAPI document does not describe".to_string(),
            endpoints: undocumented,
        });
    }

    groups.sort_by_key(|group| {
        TAG_ORDER
            .iter()
            .position(|tag| *tag == group.tag)
            .unwrap_or(TAG_ORDER.len())
    });

    let overall = counts.overall();

    let stats = telemetry::service_stats();
    StatusResponse {
        service: ServiceInfo {
            name: "scraper".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            environment: environment_label(),
            uptime_secs: stats.uptime_secs,
            started_at_ms: stats.started_at_ms,
            documented_operations: CATALOG.len(),
        },
        cold_start: stats.requests_total == 0,
        persistence: telemetry::persistence(),
        throughput: telemetry::throughput_series(telemetry::now_secs())
            .into_iter()
            .map(|(t, requests)| ThroughputPoint { t, requests })
            .collect(),
        stats,
        overall,
        counts,
        groups,
        generated_at_ms: telemetry::now_ms(),
    }
}

/// Deployment label shown in the page header.
///
/// Read straight from the environment instead of through [`crate::config::CONFIG`]:
/// that static is fail-fast by design and calls `process::exit` when a required
/// variable is missing, which is right for the server but wrong for a label
/// rendered by a test. `APP_ENVIRONMENT` is the same key `AppConfig` reads, and
/// `RUN_MODE` is the file-layer selector, so the label agrees with the config
/// in every real deployment.
fn environment_label() -> String {
    crate::app::environment_label()
}

fn tag_description(tag: &str) -> String {
    TAG_DESCRIPTIONS
        .iter()
        .find(|(name, _)| name == tag)
        .map(|(_, description)| description.clone())
        .unwrap_or_default()
}

pub(super) fn health_class(health: Health) -> &'static str {
    match health {
        Health::Ok => "ok",
        Health::Warn => "warn",
        Health::Error => "error",
        Health::Idle => "idle",
        Health::Stale => "stale",
    }
}

#[allow(dead_code)]
pub(super) fn health_label(health: Health) -> &'static str {
    match health {
        Health::Ok => "ok",
        Health::Warn => "warn",
        Health::Error => "error",
        Health::Idle => "idle",
        Health::Stale => "stale",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_path_fills_known_parameters() {
        assert_eq!(
            sample_path("/api/anime/detail/{slug}"),
            "/api/anime/detail/toaru-anbu-item-sub-indo"
        );
        assert_eq!(
            sample_path("/api/anime/full/{slug}"),
            "/api/anime/full/tani-episode-11-sub-indo"
        );
        assert_eq!(
            sample_path("/api/anime2/search/{slug}"),
            "/api/anime2/search/isekai"
        );
        assert_eq!(
            sample_path("/api/anime/latest/{slug}"),
            "/api/anime/latest/1"
        );
        assert_eq!(
            sample_path("/api/komik/detail/{slug}"),
            "/api/komik/detail/komik-one-piece-indo"
        );
        assert_eq!(
            sample_path("/api/komik/genre/{slug}/{page}"),
            "/api/komik/genre/isekai/1"
        );
        assert_eq!(
            sample_path("/api/komik/popular/{slug}"),
            "/api/komik/popular/1"
        );
        assert_eq!(
            sample_path("/download"),
            "/download?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DdQw4w9WgXcQ"
        );
        assert_eq!(
            sample_path("/search/weather"),
            "/search/weather?city=jakarta"
        );
        assert_eq!(sample_path("/image/brat"), "/image/brat?text=hello+world");
        assert_eq!(
            sample_path("/file/yt_merge/{filename}"),
            "/file/yt_merge/merged.mp4"
        );
        assert_eq!(sample_path("/x/{unknown}/y"), "/x/example/y");
    }

    #[test]
    fn sample_path_leaves_unbalanced_braces_alone() {
        assert_eq!(sample_path("/broken/{slug"), "/broken/{slug");
    }

    #[test]
    fn dashboard_paths_are_excluded_from_the_monitor() {
        assert!(is_dashboard_path("/"));
        assert!(is_dashboard_path("/api/status"));
        assert!(is_dashboard_path("/docs"));
        assert!(is_dashboard_path("/docs/"));
        assert!(is_dashboard_path("/favicon.ico"));
        assert!(!is_dashboard_path("/api/anime"));
        // `/health` is a real endpoint: monitoring it is the point.
        assert!(!is_dashboard_path("/health"));
    }

    #[test]
    fn catalog_covers_every_documented_module() {
        let tags: Vec<&str> = CATALOG.iter().map(|entry| entry.tag.as_str()).collect();
        for tag in [
            "anime", "anime2", "komik", "download", "image", "misc", "stalk", "search", "tool",
        ] {
            assert!(tags.contains(&tag), "catalog is missing the `{tag}` module");
        }
        assert!(
            CATALOG.len() >= 79,
            "catalog looks truncated: {}",
            CATALOG.len()
        );
    }

    #[test]
    fn snapshot_reports_every_documented_endpoint_once() {
        let snap = snapshot();
        let listed: usize = snap.groups.iter().map(|group| group.endpoints.len()).sum();
        assert_eq!(listed, snap.counts.total);
        assert!(
            snap.counts.ok + snap.counts.warn + snap.counts.error + snap.counts.idle
                == snap.counts.total
        );
        assert!(
            snap.counts.total >= 76,
            "monitor is missing endpoints: {}",
            snap.counts.total
        );
    }

    #[test]
    fn a_stale_failure_does_not_raise_a_permanent_alarm() {
        // Regression: once counters survive restarts, an endpoint that 500'd
        // days ago and was never called again used to keep the whole dashboard
        // in `error` forever. The verdict must decay to `stale` instead.
        let mut counts = HealthCounts::default();
        counts.tally(Health::Stale);
        counts.tally(Health::Ok);
        assert_eq!(counts.error, 0);
        assert_eq!(counts.overall(), Health::Ok, "a stale row must not alarm");

        // With nothing fresh observed at all, `stale` is the honest verdict.
        let mut only_stale = HealthCounts::default();
        only_stale.tally(Health::Stale);
        assert_eq!(only_stale.overall(), Health::Stale);

        // A real failure still outranks everything.
        let mut failing = HealthCounts::default();
        failing.tally(Health::Error);
        failing.tally(Health::Ok);
        assert_eq!(failing.overall(), Health::Error);
    }

    #[test]
    fn every_health_variant_has_a_class_and_a_label() {
        for health in [
            Health::Ok,
            Health::Warn,
            Health::Error,
            Health::Idle,
            Health::Stale,
        ] {
            assert!(!health_class(health).is_empty());
            assert!(!health_label(health).is_empty());
        }
    }

    #[test]
    fn group_badges_only_list_states_that_occurred() {
        // An empty group renders no badge; a tally only counts what happened.
        let mut counts = HealthCounts::default();
        counts.tally(Health::Ok);
        assert_eq!(counts.total, 1);
        assert_eq!(counts.ok, 1);
    }
}
