//! Index-aligned route metadata and counters for the static plugin catalog.
//!
//! Metadata is searched; counters are updated or scanned. Keeping them in
//! separate fixed arrays avoids loading route strings while aggregating totals.
//! The sparse map only holds routes absent from the running plugin catalog,
//! including unmatched requests and history restored from an older deployment.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use dashmap::DashMap;

use super::{EndpointMetrics, EndpointSnapshot};
use crate::observability::status_store::PersistedEndpoint;

struct Route {
    method: &'static str,
    path: &'static str,
    key: String,
}

pub(super) struct EndpointRegistry {
    routes: Box<[Route]>,
    counters: Box<[EndpointMetrics]>,
    other: DashMap<String, Arc<EndpointMetrics>>,
}

/// A plugin counter is borrowed for the whole request. Sparse counters retain
/// ownership without holding a DashMap shard guard across the handler's await.
pub(super) enum Counter<'a> {
    Plugin(&'a EndpointMetrics),
    Other(Arc<EndpointMetrics>),
}

impl Deref for Counter<'_> {
    type Target = EndpointMetrics;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Plugin(metrics) => metrics,
            Self::Other(metrics) => metrics,
        }
    }
}

impl EndpointRegistry {
    pub(super) fn new(routes: impl IntoIterator<Item = (&'static str, &'static str)>) -> Self {
        let mut routes: Vec<_> = routes
            .into_iter()
            .map(|(method, path)| Route {
                method,
                path,
                key: format!("{method} {path}"),
            })
            .collect();
        routes.sort_unstable_by_key(|route| (route.method, route.path));
        let counters = (0..routes.len())
            .map(|_| EndpointMetrics::default())
            .collect();
        Self {
            routes: routes.into_boxed_slice(),
            counters,
            other: DashMap::new(),
        }
    }

    fn index_of(&self, method: &str, path: &str) -> Option<usize> {
        self.routes
            .binary_search_by(|route| (route.method, route.path).cmp(&(method, path)))
            .ok()
    }

    pub(super) fn for_route(&self, method: &str, path: &str) -> Counter<'_> {
        match self.index_of(method, path) {
            Some(index) => Counter::Plugin(&self.counters[index]),
            None => self.other_counter(&format!("{method} {path}")),
        }
    }

    fn other_counter(&self, key: &str) -> Counter<'_> {
        if let Some(existing) = self.other.get(key) {
            return Counter::Other(Arc::clone(existing.value()));
        }
        let entry = self
            .other
            .entry(key.to_owned())
            .or_insert_with(|| Arc::new(EndpointMetrics::default()));
        Counter::Other(Arc::clone(entry.value()))
    }

    pub(super) fn seed(&self, key: &str, row: &PersistedEndpoint) {
        if let Some((method, path)) = key.split_once(' ')
            && let Some(index) = self.index_of(method, path)
        {
            self.counters[index].seed(row);
        } else {
            self.other_counter(key).seed(row);
        }
    }

    pub(super) fn snapshot_of(&self, key: &str) -> Option<EndpointSnapshot> {
        if let Some((method, path)) = key.split_once(' ')
            && let Some(index) = self.index_of(method, path)
        {
            let metrics = &self.counters[index];
            return metrics
                .observed
                .load(Ordering::Relaxed)
                .then(|| metrics.snapshot(key));
        }
        self.other.get(key).map(|entry| entry.snapshot(key))
    }

    pub(super) fn snapshot_all(&self) -> Vec<EndpointSnapshot> {
        let mut snapshots = Vec::with_capacity(self.routes.len() + self.other.len());
        self.for_each(|key, metrics| {
            if metrics.observed.load(Ordering::Relaxed) {
                snapshots.push(metrics.snapshot(key));
            }
        });
        snapshots
    }

    pub(super) fn for_each(&self, mut visit: impl FnMut(&str, &EndpointMetrics)) {
        for (route, metrics) in self.routes.iter().zip(&self.counters) {
            visit(&route.key, metrics);
        }
        for entry in self.other.iter() {
            visit(entry.key(), entry.value());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_stay_invisible_until_requested_or_restored()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = EndpointRegistry::new([("GET", "/health"), ("GET", "/idle")]);
        assert!(registry.snapshot_all().is_empty());
        assert!(registry.snapshot_of("GET /health").is_none());

        let metrics = registry.for_route("GET", "/health");
        metrics.start();
        let active = registry
            .snapshot_of("GET /health")
            .ok_or("active request")?;
        assert_eq!(active.in_flight, 1);
        assert_eq!(active.requests, 0);
        metrics.finish(200, 1500);

        let completed = registry
            .snapshot_of("GET /health")
            .ok_or("finished request")?;
        assert_eq!(completed.requests, 1);
        assert_eq!(completed.ok, 1);
        assert_eq!(completed.in_flight, 0);
        assert_eq!(completed.avg_latency_ms, 1.5);
        assert_eq!(registry.snapshot_all().len(), 1);
        assert!(registry.snapshot_of("GET /idle").is_none());
        Ok(())
    }

    #[test]
    fn method_and_route_template_identify_independent_counters()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = EndpointRegistry::new([
            ("POST", "/items/{id}"),
            ("GET", "/items/{id}"),
            ("GET", "/items"),
        ]);
        for (method, path, status) in [
            ("GET", "/items/{id}", 200),
            ("POST", "/items/{id}", 400),
            ("GET", "/items", 500),
        ] {
            let metrics = registry.for_route(method, path);
            metrics.start();
            metrics.finish(status, 100);
        }
        for (key, status) in [
            ("GET /items/{id}", 200),
            ("POST /items/{id}", 400),
            ("GET /items", 500),
        ] {
            let snapshot = registry.snapshot_of(key).ok_or("recorded route")?;
            assert_eq!(snapshot.requests, 1, "{key}");
            assert_eq!(snapshot.last_status, status, "{key}");
        }
        Ok(())
    }

    #[test]
    fn hydration_adds_history_and_keeps_retired_and_empty_rows()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = EndpointRegistry::new([("GET", "/health"), ("GET", "/empty")]);
        let metrics = registry.for_route("GET", "/health");
        metrics.start();
        metrics.finish(200, 2000);
        let history = PersistedEndpoint {
            requests: 4,
            ok: 3,
            server_errors: 1,
            total_micros: 4000,
            max_micros: 3000,
            last_status: 500,
            last_error_status: 500,
            ..Default::default()
        };
        registry.seed("GET /health", &history);
        registry.seed("GET /retired", &history);
        registry.seed("GET /empty", &PersistedEndpoint::default());
        registry.seed("legacy-key", &PersistedEndpoint::default());

        let snapshot = registry
            .snapshot_of("GET /health")
            .ok_or("restored route")?;
        assert_eq!(snapshot.requests, 5);
        assert_eq!(snapshot.ok, 4);
        assert_eq!(snapshot.server_errors, 1);
        assert_eq!(snapshot.avg_latency_ms, 1.2);
        assert_eq!(snapshot.max_latency_ms, 3.0);
        assert_eq!(snapshot.last_error_status, Some(500));
        assert_eq!(registry.snapshot_all().len(), 4);
        assert!(registry.snapshot_of("legacy-key").is_some());

        let mut requests = 0;
        registry.for_each(|_, metrics| {
            requests += metrics.requests.load(Ordering::Relaxed);
        });
        assert_eq!(requests, 9);
        Ok(())
    }

    #[test]
    fn a_fresh_success_outranks_historical_errors() -> Result<(), Box<dyn std::error::Error>> {
        let registry = EndpointRegistry::new([("GET", "/recovered")]);
        let metrics = registry.for_route("GET", "/recovered");
        for _ in 0..8 {
            metrics.start();
            metrics.finish(502, 100);
        }
        // The endpoint recovers: the last call succeeds.
        metrics.start();
        metrics.finish(200, 100);
        let snapshot = registry
            .snapshot_of("GET /recovered")
            .ok_or("counted route")?;
        assert_eq!(snapshot.requests, 9);
        assert_eq!(snapshot.last_status, 200);
        assert!(
            snapshot.error_rate > 0.5,
            "historical error rate is still reported"
        );
        assert_eq!(
            snapshot.health,
            crate::observability::telemetry::Health::Ok,
            "a fresh success must not stay marked failing"
        );

        // A fresh 5xx is still an error.
        metrics.start();
        metrics.finish(500, 100);
        let snapshot = registry
            .snapshot_of("GET /recovered")
            .ok_or("counted route")?;
        assert_eq!(
            snapshot.health,
            crate::observability::telemetry::Health::Error
        );
        Ok(())
    }

    #[test]
    fn fallback_handles_unmatched_requests_and_unknown_methods() {
        let registry = EndpointRegistry::new([("GET", "/health")]);
        for (method, path, status) in [
            ("GET", "(unmatched)", 404),
            ("HEAD", "/health", 200),
            ("POST", "/health", 405),
        ] {
            let metrics = registry.for_route(method, path);
            metrics.start();
            metrics.finish(status, 10);
            let key = format!("{method} {path}");
            assert_eq!(
                registry.snapshot_of(&key).map(|s| s.last_status),
                Some(status)
            );
        }
        assert_eq!(registry.snapshot_all().len(), 3);
        assert!(registry.snapshot_of("GET /health").is_none());
    }

    #[test]
    fn concurrent_requests_share_one_stable_plugin_counter()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = EndpointRegistry::new([("GET", "/health")]);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..128 {
                        let metrics = registry.for_route("GET", "/health");
                        metrics.start();
                        metrics.finish(200, 1000);
                    }
                });
            }
        });
        let snapshot = registry.snapshot_of("GET /health").ok_or("counted route")?;
        assert_eq!(snapshot.requests, 512);
        assert_eq!(snapshot.ok, 512);
        assert_eq!(snapshot.in_flight, 0);
        assert_eq!(snapshot.avg_latency_ms, 1.0);
        assert_eq!(registry.snapshot_all().len(), 1);
        Ok(())
    }
}
