//! Regression coverage for the `tracing` / `tracing-attributes` bump.
//! Several async handlers are annotated with `#[instrument]` (tracing-attributes
//! moved from `syn` 2 to `syn` 3 in `tracing-attributes` 0.1.32), and nothing
//! else asserts that instrumentation still emits spans under the new version.

use std::sync::{Arc, Mutex};

use app::features::tools::DomainParams;
use app::features::tools::whois::whois_handler;
use laravel::http::Query;
use tracing::dispatcher;
use tracing::span::{Attributes, Record};
use tracing::{Event, Id, Metadata, Subscriber};

/// Captures the name of every span the default subscriber sees.
struct SpanStore(Arc<Mutex<Vec<String>>>);

impl SpanStore {
    fn new() -> (Self, Arc<Mutex<Vec<String>>>) {
        let inner = Arc::new(Mutex::new(Vec::new()));
        (Self(inner.clone()), inner)
    }
}

impl Subscriber for SpanStore {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, attrs: &Attributes<'_>) -> Id {
        self.0
            .lock()
            .unwrap_or_else(|failed| failed.into_inner())
            .push(attrs.metadata().name().into());
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}
    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}
    fn event(&self, _event: &Event<'_>) {}
    fn enter(&self, _span: &Id) {}
    fn exit(&self, _span: &Id) {}
}

#[tokio::test]
async fn instrumented_handler_emits_a_span() {
    let (subscriber, store) = SpanStore::new();
    let dispatch = dispatcher::Dispatch::new(subscriber);
    let _guard = dispatcher::set_default(&dispatch);

    // The WHOIS upstream is unreachable offline; the handler must still enter
    // its instrumented span before failing on the network call.
    let _ = whois_handler(Query(DomainParams {
        domain: Some("example.com".into()),
    }))
    .await;

    let names = store.lock().unwrap_or_else(|failed| failed.into_inner());
    assert!(
        names.iter().any(|name| name.contains("whois_handler")),
        "expected an instrumented span for `whois_handler`, got {names:?}",
    );
}
