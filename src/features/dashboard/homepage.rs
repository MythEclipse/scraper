//! Dashboard homepage endpoint.
//!
//! `GET /` renders the snapshot built by [`super::snapshot`] as a server-rendered
//! page; the page's own script then polls `GET /api/status` to stay live.
//!
//! Layout: a full-bleed "mission control" view. An ambient canvas drifts behind
//! the content, the masthead carries the verdict and a floating metric cluster
//! (no cards), a full-width traffic band draws the 60-second series, and the
//! endpoint monitor is a borderless ledger grouped by tag.

use axum::http::header;
use axum::response::{Html, IntoResponse};
use laravel::http::Response;

use super::snapshot::{
    self, EndpointView, StatusResponse, ThroughputPoint, health_class, health_label,
};
use crate::observability::telemetry::Health;

/// `GET /` — the public homepage and dashboard.
#[utoipa::path(get, path = "/", tag = "service", operation_id = "homepage", responses((status = 200, description = "Dashboard homepage")))]
pub async fn handler() -> Response {
    let mut response =
        Response::from_http(Html(render_page(&snapshot::snapshot())).into_response());
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

// ============================================================================
// HTML rendering
// ============================================================================

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn fmt_duration(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let minutes = (secs % 3_600) / 60;
    let seconds = secs % 60;
    if days > 0 {
        format!("{days}h {hours}j {minutes}m")
    } else if hours > 0 {
        format!("{hours}j {minutes}m {seconds}s")
    } else if minutes > 0 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{seconds}s")
    }
}

fn fmt_percent(fraction: f64) -> String {
    format!("{:.2}%", fraction * 100.0)
}

fn render_page(snapshot: &StatusResponse) -> String {
    let mut html = String::with_capacity(96 * 1024);
    html.push_str(PAGE_HEAD);
    html.push_str(&render_mast(snapshot));
    html.push_str(&render_tape(snapshot));
    html.push_str(&render_ledger(snapshot));
    html.push_str(PAGE_FOOT);
    html
}

/// The masthead: the verdict on the left, a floating metric cluster on the
/// right. No boxes — typography and hairlines carry the hierarchy.
fn render_mast(snapshot: &StatusResponse) -> String {
    let overall = health_class(snapshot.overall);
    let status_text = match snapshot.overall {
        Health::Ok => "All endpoints healthy",
        Health::Warn => "Some endpoints are rejecting requests",
        Health::Error => "An endpoint is failing",
        Health::Idle => "Waiting for the first request",
        Health::Stale => "Last observation is old",
    };
    let env = escape_html(&snapshot.service.environment);
    let version = escape_html(&snapshot.service.version);
    let stats = &snapshot.stats;
    let counts = &snapshot.counts;
    let err_detail = format!(
        "{} ok · {} 4xx · {} 5xx",
        stats.ok, stats.client_errors, stats.server_errors
    );
    // Only non-zero buckets are named, so the caption stays one line in the
    // common case and still reports every state that actually occurs.
    let mut tally = vec![format!("{} ok", counts.ok)];
    for (name, value) in [
        ("warn", counts.warn),
        ("error", counts.error),
        ("stale", counts.stale),
        ("idle", counts.idle),
    ] {
        if value > 0 {
            tally.push(format!("{value} {name}"));
        }
    }
    let ep_detail = format!(
        "{} · of {} documented",
        tally.join(" · "),
        snapshot.service.documented_operations
    );

    format!(
        r##"<header class="masthead">
  <div class="mast-copy">
    <div class="brand-lockup">
      <img src="/favicon.svg" alt="Scraper API pixel logo" width="40" height="40" class="brand-mark" />
      <div class="brand-meta">
        <span class="brand-name">SCRAPER<span>API</span></span>
        <p class="kicker">v{version} <span>·</span> {env}</p>
      </div>
    </div>
    <h1>Every endpoint,<br />one live pulse.</h1>
    <p class="tagline">Anime, comics, social media, media downloads, and everyday utilities — scraped behind one API and monitored here, endpoint by endpoint.</p>
    <div class="verdict overall-{overall}" id="overall"><span class="pulse" aria-hidden="true"></span><span id="overall-text">{status_text}</span></div>
  </div>
  <div class="cluster" aria-label="Service metrics">
    <div class="m">
      <span class="m-label">Total requests</span>
      <b class="m-value" id="stat-total">{total}</b>
      <span class="m-note">lifetime</span>
    </div>
    <div class="m">
      <span class="m-label">Requests / min</span>
      <b class="m-value" id="stat-rpm">{rpm}</b>
      <span class="m-note">last 60 seconds</span>
    </div>
    <div class="m">
      <span class="m-label">In flight</span>
      <b class="m-value" id="stat-inflight">{inflight}</b>
      <span class="m-note">being handled</span>
    </div>
    <div class="m">
      <span class="m-label">Error rate</span>
      <b class="m-value" id="stat-errors">{errors}</b>
      <span class="m-note" id="stat-error-detail">{err_detail}</span>
    </div>
    <div class="m">
      <span class="m-label">Monitored endpoints</span>
      <b class="m-value" id="stat-endpoints">{endpoints}</b>
      <span class="m-note" id="stat-endpoint-detail">{ep_detail}</span>
    </div>
  </div>
</header>"##,
        total = stats.requests_total,
        rpm = stats.requests_last_minute,
        inflight = stats.in_flight,
        errors = fmt_percent(stats.error_rate),
        endpoints = counts.total,
    )
}

/// Human wording for the storage backend.
///
/// `memory` is not an error — it is the honest label for a deployment with no
/// Redis, where the numbers restart with the process.
fn persistence_label(persistence: &str) -> &'static str {
    match persistence {
        "redis" => "persisted in Redis",
        _ => "in-process",
    }
}

/// The full-bleed traffic band: a 60-second time series drawn edge to edge,
/// with the deployment facts and API links on a single hairline footer.
fn render_tape(snapshot: &StatusResponse) -> String {
    let (spark_line, spark_area) = spark_paths(&snapshot.throughput);
    let peak = snapshot
        .throughput
        .iter()
        .map(|p| p.requests)
        .max()
        .unwrap_or(0);
    let pulse_total = snapshot.throughput.iter().map(|p| p.requests).sum::<u64>();

    format!(
        r##"<section class="tape" aria-label="Traffic in the last 60 seconds">
  <div class="tape-head">
    <span class="tape-title">Traffic — last 60 seconds</span>
    <span class="tape-stat">peak <b id="pulse-peak">{peak}</b>/s <span class="sep">·</span> <b id="pulse-total">{pulse_total}</b> total</span>
  </div>
  <svg id="spark" viewBox="0 0 600 56" preserveAspectRatio="none" role="img"
       aria-label="Per-second request traffic over the last 60 seconds">
    <defs>
      <linearGradient id="sparkGrad" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color="#3fe0c4" stop-opacity=".32" />
        <stop offset="100%" stop-color="#3fe0c4" stop-opacity="0" />
      </linearGradient>
    </defs>
    <path class="spark-area" id="spark-area" d="{spark_area}" />
    <path class="spark-line" id="spark-line" d="{spark_line}" />
  </svg>
  <div class="tape-axis" aria-hidden="true"><span>-60s</span><span>-45s</span><span>-30s</span><span>-15s</span><span>now</span></div>
  <div class="tape-foot">
    <span class="fact">uptime <b id="uptime">{uptime}</b></span>
    <span class="fact">{ops} documented endpoints</span>
    <span class="fact">stats <b id="persistence">{persistence_label}</b></span>
    <span class="fact fact-live">live <b id="updated">just now</b></span>
    <nav class="links" aria-label="API links">
      <a href="/docs">Swagger UI</a>
      <a href="/api-docs/openapi.json">OpenAPI JSON</a>
      <a href="/api/status">Status JSON</a>
      <a href="/health">Health</a>
    </nav>
  </div>
</section>"##,
        uptime = fmt_duration(snapshot.service.uptime_secs),
        ops = snapshot.service.documented_operations,
        persistence_label = persistence_label(snapshot.persistence),
    )
}

/// The endpoint ledger: a borderless list of every documented operation,
/// grouped by tag. The only chrome is a hairline between rows and the health
/// colour on the left edge.
fn render_ledger(snapshot: &StatusResponse) -> String {
    let mut html = String::with_capacity(64 * 1024);
    html.push_str(
        r##"<section class="ledger">
  <div class="ledger-head">
    <div>
      <h2>Monitor per endpoint</h2>
      <p class="section-note">Health follows the latest call; a stale verdict means the last observation is too old to judge.</p>
    </div>
    <div class="controls">
      <input id="search" type="search" placeholder="Search path or endpoint name…" autocomplete="off" />
      <div class="filters" id="filters">
        <button class="filter active" data-filter="all">All</button>
        <button class="filter" data-filter="error"><span class="fdot"></span>Error</button>
        <button class="filter" data-filter="warn"><span class="fdot"></span>Warn</button>
        <button class="filter" data-filter="stale"><span class="fdot"></span>Stale</button>
        <button class="filter" data-filter="idle"><span class="fdot"></span>Idle</button>
      </div>
    </div>
  </div>
"##,
    );

    // Rendered hidden when traffic already exists; the poller toggles it, so a
    // service that goes quiet does not keep a stale "no traffic yet" claim.
    html.push_str(&format!(
        r##"  <p class="cold-start" id="cold-start"{}>No requests recorded since process start — every endpoint shows <b>idle</b> until it is called.</p>
"##,
        if snapshot.cold_start { "" } else { " hidden" }
    ));

    for group in &snapshot.groups {
        html.push_str(&format!(
            r##"  <details class="group" open data-tag="{tag}">
    <summary>
      <span class="group-name">{tag}</span>
      <span class="group-desc">{desc}</span>
      <span class="group-badges" data-group-badges="{tag}">{badges}</span>
      <span class="group-count" data-group-count="{tag}">{n} {noun}</span>
    </summary>
    <div class="table-wrap">
      <table>
        <thead>
          <tr>
            <th class="col-status">Status</th>
            <th class="col-method">Method</th>
            <th class="col-path">Path</th>
            <th class="col-num">Request</th>
            <th class="col-num">Error</th>
            <th class="col-num">Avg ms</th>
            <th class="col-num">Max ms</th>
            <th class="col-num">Last</th>
          </tr>
        </thead>
        <tbody data-tbody="{tag}">
"##,
            tag = escape_html(&group.tag),
            desc = escape_html(&group.description),
            n = group.endpoints.len(),
            noun = if group.endpoints.len() == 1 {
                "endpoint"
            } else {
                "endpoints"
            },
            badges = group_badges(&group.endpoints),
        ));
        for endpoint in &group.endpoints {
            html.push_str(&render_row(endpoint));
        }
        html.push_str("        </tbody>\n      </table>\n    </div>\n  </details>\n");
    }

    html.push_str("</section>\n");
    html
}

/// SVG path data for the throughput sparkline, as `(line, area)`.
///
/// Computed server-side so the panel is drawn on first paint instead of staying
/// blank until the first poll five seconds later. Mirrors `renderSpark` in the
/// page script, including the fixed 600×56 viewBox.
fn spark_paths(points: &[ThroughputPoint]) -> (String, String) {
    const W: f64 = 600.0;
    const H: f64 = 56.0;
    const PAD: f64 = 4.0;

    if points.is_empty() {
        return (String::new(), String::new());
    }

    let peak = points.iter().map(|p| p.requests).max().unwrap_or(0);
    // A flat-zero minute needs a visible baseline, not a divide by zero.
    let scale = if peak > 0 { peak as f64 } else { 1.0 };
    let step = if points.len() > 1 {
        W / (points.len() - 1) as f64
    } else {
        W
    };
    let usable = H - PAD * 2.0;

    let mut line = String::with_capacity(points.len() * 16);
    for (index, point) in points.iter().enumerate() {
        let x = index as f64 * step;
        let y = PAD + usable - (point.requests as f64 / scale) * usable;
        line.push_str(&format!(
            "{}{x:.1} {y:.1} ",
            if index == 0 { "M" } else { "L" }
        ));
    }
    let line = line.trim_end().to_string();
    let area = format!("{line} L{W:.0} {H:.0} L0 {H:.0} Z");
    (line, area)
}

/// A latency figure with a proportional bar underneath the number's own scale.
///
/// `slow_ms` is the threshold above which the bar turns amber: past that, the
/// endpoint is slow enough that the colour is the useful signal.
fn latency_cell(value_ms: f64, max_ms: f64) -> String {
    const SLOW_MS: f64 = 1500.0;
    let ratio = if max_ms > 0.0 {
        (value_ms / max_ms).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // 34px is the widest bar that still leaves room for the number on a
    // narrow column; the minimum keeps a sub-millisecond value visible.
    let width = (ratio * 34.0).max(2.0);
    let class = if value_ms >= SLOW_MS {
        "lat-bar is-slow"
    } else {
        "lat-bar"
    };
    format!(
        r##"<span class="lat"><span class="{class}" style="width:{width:.0}px"></span>{value_ms:.1}ms</span>"##
    )
}

/// Compact per-group health tally (`2 error`, `1 warn`) for the summary line.
///
/// Rendered server-side so a collapsed group still tells you it contains a
/// failure without expanding it; the poller rebuilds it from the JSON.
fn group_badges(endpoints: &[EndpointView]) -> String {
    let mut error = 0;
    let mut warn = 0;
    let mut stale = 0;
    for endpoint in endpoints {
        match endpoint.health {
            Health::Error => error += 1,
            Health::Warn => warn += 1,
            Health::Stale => stale += 1,
            _ => {}
        }
    }
    let mut out = String::new();
    for (count, class) in [(error, "error"), (warn, "warn"), (stale, "stale")] {
        if count > 0 {
            out.push_str(&format!(
                r##"<span class="gbadge gbadge-{class}">{count}</span>"##
            ));
        }
    }
    out
}

fn render_row(endpoint: &EndpointView) -> String {
    let health = endpoint.health;
    let class = health_class(health);
    let label = health_label(health);
    let last = match endpoint.last_status {
        Some(status) => format!("<span class=\"code code-{class}\">{status}</span>"),
        None => "<span class=\"muted\">—</span>".to_string(),
    };
    // Latency renders as a number plus a proportional bar, so the column reads
    // as a chart instead of a list of figures. The bar is relative to the
    // endpoint's own max: this is a within-row comparison, not a cross-row one,
    // which would need a page-wide scale to mean anything.
    let avg = if endpoint.requests == 0 {
        "—".to_string()
    } else {
        latency_cell(endpoint.avg_latency_ms, endpoint.max_latency_ms)
    };
    let max = if endpoint.requests == 0 {
        "—".to_string()
    } else {
        format!("{:.1}ms", endpoint.max_latency_ms)
    };
    let error = if endpoint.requests == 0 {
        "—".to_string()
    } else {
        fmt_percent(endpoint.error_rate)
    };

    format!(
        r##"          <tr data-key="{key}" data-health="{class}">
            <td><span class="pill pill-{class}"><span class="dot"></span>{label}</span></td>
            <td><span class="method">{method}</span></td>
            <td class="path-cell">
              <a class="path" href="{sample}">{path}</a>
              <span class="summary">{summary}</span>
            </td>
            <td class="num" data-field="requests">{requests}</td>
            <td class="num" data-field="error_rate">{error}</td>
            <td class="num" data-field="avg" data-avg-ms="{avg_ms}">{avg}</td>
            <td class="num" data-field="max">{max}</td>
            <td class="num" data-field="last">{last}</td>
          </tr>
"##,
        key = escape_html(&endpoint.key),
        method = escape_html(&endpoint.method),
        path = escape_html(&endpoint.path),
        sample = escape_html(&endpoint.sample),
        summary = escape_html(&endpoint.summary),
        requests = endpoint.requests,
        avg_ms = endpoint.avg_latency_ms,
    )
}

// ============================================================================
// Static assets
// ============================================================================

const PAGE_HEAD: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<meta name="color-scheme" content="dark" />
<meta name="theme-color" content="#04070b" />
<meta name="description" content="Scraper API — multi-source API for anime, comics, social media, media downloads, and utilities with live per-endpoint monitoring and public statistics." />
<meta name="keywords" content="scraper api, live status monitor, anime api, comic api, media downloader api, rust api, openapi" />
<meta name="author" content="Asep Haryana Saputra" />
<meta name="robots" content="index, follow, max-image-preview:large" />
<link rel="canonical" href="https://scraper.asepharyana.my.id/" />
<title>Scraper API — Live Status &amp; Endpoint Monitor</title>
<link rel="icon" href="/favicon.svg" type="image/svg+xml" />
<link rel="icon" href="/favicon.ico" sizes="any" />
<link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180" />
<link rel="manifest" href="/site.webmanifest" />
<meta property="og:type" content="website" />
<meta property="og:site_name" content="Scraper API" />
<meta property="og:locale" content="en_US" />
<meta property="og:title" content="Scraper API — Live Status &amp; Endpoint Monitor" />
<meta property="og:description" content="Anime, comics, social media, media downloads, and everyday utilities — scraped behind one API and monitored live, endpoint by endpoint." />
<meta property="og:url" content="https://scraper.asepharyana.my.id/" />
<meta property="og:image" content="https://scraper.asepharyana.my.id/og-image.png" />
<meta property="og:image:type" content="image/png" />
<meta property="og:image:width" content="1200" />
<meta property="og:image:height" content="630" />
<meta property="og:image:alt" content="Scraper API pixelated mission-control live monitor banner" />
<meta name="twitter:card" content="summary_large_image" />
<meta name="twitter:title" content="Scraper API — Live Status &amp; Endpoint Monitor" />
<meta name="twitter:description" content="Anime, comics, social media, media downloads, and everyday utilities — scraped behind one API and monitored live." />
<meta name="twitter:image" content="https://scraper.asepharyana.my.id/og-image.png" />
<meta name="twitter:image:alt" content="Scraper API pixelated mission-control live monitor banner" />
<script type="application/ld+json">
{"@context":"https://schema.org","@type":"WebAPI","name":"Scraper API","url":"https://scraper.asepharyana.my.id/","documentation":"https://scraper.asepharyana.my.id/docs","description":"Multi-source API for anime, comics, social media, media downloads, and everyday utilities with live per-endpoint monitoring.","logo":"https://scraper.asepharyana.my.id/icon-512.png","provider":{"@type":"Person","name":"Asep Haryana Saputra","url":"https://scraper.asepharyana.my.id/"}}
</script>
<style>
:root {
  --void: #04070b;
  --ink: #e9f3f4;
  --muted: #8fa4ab;
  --faint: #6c8189;
  --method: #8ecdff;
  --line: rgba(120, 170, 180, .14);
  --line-soft: rgba(120, 170, 180, .07);
  --line-strong: rgba(120, 190, 200, .3);
  --signal: #3fe0c4;
  --signal-2: #ffb454;
  --ok: #3fe0c4;
  --warn: #ffb454;
  --error: #ff6b7a;
  --idle: #5b6d74;
  --stale: #b79cff;
  --mono: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace;
  --sans: "Inter", "Segoe UI", system-ui, -apple-system, BlinkMacSystemFont, sans-serif;
  --pad: clamp(16px, 4vw, 56px);
}
* { box-sizing: border-box; }
html, body { margin: 0; padding: 0; }
html { scroll-behavior: smooth; }
body {
  background: var(--void);
  color: var(--ink);
  font-family: var(--sans);
  line-height: 1.55;
  min-height: 100vh;
  padding-bottom: 40px;
  overflow-x: hidden;
  -webkit-font-smoothing: antialiased;
}
/* Full-bleed ambient field + vignette: content floats directly on it. */
#field { position: fixed; inset: 0; width: 100%; height: 100%; z-index: -2; pointer-events: none; }
body::before {
  content: ""; position: fixed; inset: 0; z-index: -1; pointer-events: none;
  background:
    repeating-linear-gradient(to bottom, rgba(255, 255, 255, .012) 0 1px, transparent 1px 4px),
    radial-gradient(1100px 640px at 78% -12%, rgba(63, 224, 196, .08), transparent 60%),
    radial-gradient(900px 520px at 4% 108%, rgba(255, 180, 84, .05), transparent 60%),
    linear-gradient(180deg, transparent 62%, rgba(4, 7, 11, .92));
}
a { color: var(--signal); text-decoration: none; }
a:hover { text-decoration: underline; }
.masthead, .tape, .ledger, footer { padding-inline: var(--pad); }
.masthead, .tape, .ledger, footer { max-width: 1320px; margin-inline: auto; }

/* ── masthead ─────────────────────────────────────────────────────── */
.masthead {
  padding-top: clamp(30px, 7vh, 78px);
  display: flex; flex-direction: column; align-items: stretch; gap: 26px;
}
.mast-copy { min-width: 0; }
.brand-lockup {
  display: inline-flex; align-items: center; gap: 14px; margin-bottom: 6px;
}
.brand-mark {
  width: 40px; height: 40px; display: block; flex: 0 0 auto;
  image-rendering: pixelated; image-rendering: crisp-edges;
  filter: drop-shadow(0 0 10px rgba(63, 224, 196, .28));
}
.brand-meta { display: flex; flex-direction: column; gap: 2px; }
.brand-name {
  font-family: var(--mono); font-size: 13px; font-weight: 700;
  letter-spacing: .24em; color: var(--ink); line-height: 1;
}
.brand-name span { color: var(--signal); margin-left: 6px; }
.kicker {
  margin: 0; font-family: var(--mono); font-size: 11px; letter-spacing: .22em;
  text-transform: uppercase; color: var(--muted); line-height: 1.2;
}
.kicker span { color: var(--faint); }
h1 {
  margin: .3em 0 0; font-size: clamp(2.6rem, 7.6vw, 5.8rem); font-weight: 600;
  letter-spacing: -.045em; line-height: .9; color: var(--ink);
}
.tagline {
  margin: 18px 0 0; max-width: 48ch; color: var(--muted); font-size: 14px;
}
.verdict {
  margin-top: 22px; display: inline-flex; align-items: center; gap: 10px;
  font-size: 14px; font-weight: 600; letter-spacing: .005em; color: var(--muted);
}
.verdict .pulse { width: 8px; height: 8px; border-radius: 0; background: currentColor; }
.overall-ok { color: var(--ok); }
.overall-warn { color: var(--warn); }
.overall-error { color: var(--error); }
.overall-idle { color: var(--idle); }
.overall-stale { color: var(--stale); }
.overall-ok .pulse, .overall-warn .pulse, .overall-error .pulse {
  box-shadow: 0 0 12px currentColor; animation: pulse 2s ease-in-out infinite;
}
@keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: .3; } }

/* Floating metric cluster: no boxes, only numbers separated by hairlines. */
/* Top hairline reads as a readout strip: one full-width band of figures. */
.cluster {
  display: flex; flex-wrap: wrap; align-items: flex-start;
  border-top: 1px solid var(--line); padding-top: 16px;
}
.m {
  display: flex; flex-direction: column; gap: 3px; flex: 1 1 0;
  padding: 2px 20px; border-left: 1px solid var(--line); min-width: 0;
}
.m:first-child { border-left: 0; padding-left: 0; }
.m:last-child { padding-right: 0; }
.m-label {
  font-family: var(--mono); font-size: 11px; letter-spacing: .18em;
  text-transform: uppercase; color: var(--muted);
}
.m-value {
  font-size: clamp(1.7rem, 3.1vw, 2.6rem); font-weight: 600; line-height: 1;
  letter-spacing: -.03em; font-variant-numeric: tabular-nums; color: var(--ink);
}
.m-note { font-family: var(--mono); font-size: 11px; color: var(--faint); }

/* ── traffic tape ─────────────────────────────────────────────────── */
.tape {
  margin-top: clamp(30px, 6vh, 60px);
  border-top: 1px solid var(--line); border-bottom: 1px solid var(--line);
  padding-block: 16px 14px; position: relative;
}
.tape::before {
  content: ""; position: absolute; inset: 44px 0 40px 0; pointer-events: none;
  background: repeating-linear-gradient(to right, var(--line-soft) 0 1px, transparent 1px 10%);
}
.tape-head { display: flex; flex-wrap: wrap; gap: 6px 20px; align-items: baseline; justify-content: space-between; }
.tape-title {
  font-family: var(--mono); font-size: 11px; letter-spacing: .2em;
  text-transform: uppercase; color: var(--muted);
}
.tape-stat { font-family: var(--mono); font-size: 12px; color: var(--faint); font-variant-numeric: tabular-nums; }
.tape-stat b { color: var(--signal); font-weight: 600; }
.tape-stat .sep { color: var(--faint); margin-inline: 4px; }
#spark { display: block; width: 100%; height: clamp(84px, 12vw, 132px); overflow: visible; position: relative; }
.spark-area { fill: url(#sparkGrad); }
.spark-line {
  fill: none; stroke: var(--signal); stroke-width: 1.6; stroke-linejoin: round;
  stroke-linecap: round; vector-effect: non-scaling-stroke;
}
.tape-axis {
  display: flex; justify-content: space-between; font-family: var(--mono);
  font-size: 10px; letter-spacing: .1em; color: var(--muted); margin-top: 4px;
}
.tape-foot {
  display: flex; flex-wrap: wrap; align-items: center; gap: 8px 22px;
  margin-top: 14px; padding-top: 12px; border-top: 1px solid var(--line-soft);
  font-family: var(--mono); font-size: 12px; color: var(--muted);
}
.fact b { color: var(--ink); font-weight: 500; }
.fact-live::before {
  content: ""; display: inline-block; width: 6px; height: 6px; border-radius: 0;
  background: var(--ok); margin-right: 6px; vertical-align: 1px;
  box-shadow: 0 0 8px rgba(63, 224, 196, .7);
}
.links { display: flex; flex-wrap: wrap; gap: 14px; margin-left: auto; }
.links a { color: var(--muted); border-bottom: 1px solid var(--line-strong); padding-bottom: 1px; transition: color .15s, border-color .15s; }
.links a:hover { color: var(--signal); border-color: var(--signal); text-decoration: none; }

/* ── ledger ───────────────────────────────────────────────────────── */
.ledger { margin-top: clamp(32px, 6vh, 64px); }
.ledger-head {
  display: flex; flex-wrap: wrap; gap: 14px 28px; align-items: flex-end;
  justify-content: space-between; margin-bottom: 16px;
}
h2 { margin: 0; font-size: clamp(1.15rem, 2vw, 1.5rem); letter-spacing: -.015em; font-weight: 600; }
.section-note { margin: 6px 0 0; color: var(--muted); font-size: 12.5px; max-width: 62ch; }
.controls { display: flex; flex-wrap: wrap; gap: 12px 22px; align-items: center; }
#search {
  background: transparent; border: 0; border-bottom: 1px solid var(--line-strong);
  color: var(--ink); border-radius: 0; padding: 8px 2px; font-family: var(--mono);
  font-size: 12.5px; min-width: 250px; outline: none;
  transition: border-color .15s, box-shadow .15s;
}
#search::placeholder { color: var(--muted); opacity: .75; }
#search:focus { border-color: var(--signal); box-shadow: 0 1px 0 0 var(--signal); }
.filters { display: flex; flex-wrap: wrap; gap: 16px; }
.filter {
  background: none; border: 0; border-bottom: 1px solid transparent; border-radius: 0;
  color: var(--muted); padding: 6px 0; cursor: pointer; font-family: var(--mono);
  font-size: 11px; letter-spacing: .12em; text-transform: uppercase; font-weight: 500;
  display: inline-flex; align-items: center; gap: 6px; transition: color .15s, border-color .15s;
}
.filter:hover { color: var(--ink); }
.filter.active { color: var(--ink); border-bottom-color: var(--signal); }
.filter .fdot { width: 6px; height: 6px; border-radius: 0; background: currentColor; }
.filter[data-filter="all"] .fdot { display: none; }
.filter[data-filter="error"] .fdot { color: var(--error); }
.filter[data-filter="warn"] .fdot { color: var(--warn); }
.filter[data-filter="stale"] .fdot { color: var(--stale); }
.filter[data-filter="idle"] .fdot { color: var(--idle); }

.cold-start {
  border-left: 2px solid var(--warn); background: rgba(255, 180, 84, .05);
  color: var(--warn); padding: 10px 14px; font-size: 12.5px; margin: 0 0 16px;
}
.group {
  border: 0; border-top: 1px solid var(--line); margin: 0; padding: 0; background: none;
}
.group + .group { margin-top: 10px; }
.group > summary {
  cursor: pointer; padding: 16px 0; display: grid;
  grid-template-columns: 12px auto minmax(0, 1fr) auto auto; align-items: baseline;
  gap: 12px; list-style: none; user-select: none;
}
.group > summary::-webkit-details-marker { display: none; }
.group > summary::before {
  content: "▸"; color: var(--signal); font-size: 10px; transition: transform .18s;
  display: inline-block; transform-origin: center;
}
.group[open] > summary::before { transform: rotate(90deg); }
.group-name {
  font-family: var(--mono); font-weight: 600; text-transform: uppercase;
  letter-spacing: .2em; font-size: 12px; color: var(--signal);
}
.group-desc { color: var(--faint); font-family: var(--mono); font-size: 11px; min-width: 0; }
.group-count { color: var(--muted); font-family: var(--mono); font-size: 11px; white-space: nowrap; }
.group-badges { display: inline-flex; gap: 5px; align-items: center; }
.gbadge {
  font-family: var(--mono); font-size: 10px; font-weight: 600; font-variant-numeric: tabular-nums;
  padding: 1px 6px; border: 1px solid transparent;
}
.gbadge-error { color: var(--error); border-color: rgba(255, 107, 122, .4); background: rgba(255, 107, 122, .08); }
.gbadge-warn { color: var(--warn); border-color: rgba(255, 180, 84, .4); background: rgba(255, 180, 84, .08); }
.gbadge-stale { color: var(--stale); border-color: rgba(183, 156, 255, .4); background: rgba(183, 156, 255, .08); }

.table-wrap { overflow-x: auto; border-top: 1px solid var(--line-soft); }
table { width: 100%; border-collapse: collapse; font-size: 12.5px; }
th {
  text-align: left; padding: 9px 10px; font-family: var(--mono); font-size: 10px;
  letter-spacing: .18em; text-transform: uppercase; color: var(--faint); font-weight: 500;
  background: rgba(4, 7, 11, .78); backdrop-filter: blur(6px); position: sticky; top: 0;
  white-space: nowrap; border-bottom: 1px solid var(--line);
}
td { padding: 9px 10px; border-bottom: 1px solid var(--line-soft); vertical-align: middle; }
tbody tr { transition: background .12s; }
tbody tr:nth-child(even) { background: rgba(120, 170, 180, .018); }
tbody tr:hover { background: linear-gradient(90deg, rgba(63, 224, 196, .07), transparent 65%); }
/* The left edge carries the health colour, so a scan of the ledger reads as a
   status strip rather than a wall of identical rows. */
tbody tr td:first-child { position: relative; }
tbody tr td:first-child::before {
  content: ""; position: absolute; inset: 0 auto 0 0; width: 2px;
  background: currentColor; opacity: 0;
}
tbody tr[data-health="error"] td:first-child::before { background: var(--error); opacity: .95; }
tbody tr[data-health="warn"] td:first-child::before { background: var(--warn); opacity: .9; }
tbody tr[data-health="stale"] td:first-child::before { background: var(--stale); opacity: .85; }
tbody tr[data-health="ok"] td:first-child::before { background: var(--ok); opacity: .6; }
tr.hidden { display: none; }
.col-num, .num { text-align: right; font-family: var(--mono); font-variant-numeric: tabular-nums; white-space: nowrap; }
.col-status { width: 96px; }
.col-method { width: 70px; }
.method { font-family: var(--mono); font-size: 10px; color: var(--method); font-weight: 600; letter-spacing: .08em; }
.path-cell { display: flex; flex-direction: column; gap: 1px; min-width: 280px; }
.path { font-family: var(--mono); font-size: 12px; color: var(--ink); word-break: break-all; }
.path:hover { color: var(--signal); }
.summary { color: var(--faint); font-size: 11px; }
.pill {
  display: inline-flex; align-items: center; gap: 6px; font-family: var(--mono);
  font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: .1em;
}
.pill .dot { width: 6px; height: 6px; border-radius: 0; background: currentColor; }
.pill-ok { color: var(--ok); }
.pill-warn { color: var(--warn); }
.pill-error { color: var(--error); }
.pill-idle { color: var(--idle); }
.pill-stale { color: var(--stale); }
.code { font-family: var(--mono); font-size: 11px; font-weight: 600; }
.code-ok { color: var(--ok); }
.code-warn { color: var(--warn); }
.code-error { color: var(--error); }
.code-stale { color: var(--stale); }
.muted { color: var(--faint); }
.lat { display: inline-flex; align-items: center; gap: 7px; justify-content: flex-end; }
.lat-bar { height: 2px; background: var(--signal); opacity: .55; min-width: 2px; }
.lat-bar.is-slow { background: var(--warn); opacity: .85; }

/* ── footer ───────────────────────────────────────────────────────── */
footer {
  margin-top: 56px; padding-top: 16px; border-top: 1px solid var(--line);
  color: var(--faint); font-family: var(--mono); font-size: 11px;
  display: flex; flex-wrap: wrap; gap: 10px 20px; justify-content: space-between;
}
footer code { font-family: var(--mono); color: var(--muted); }
@media (max-width: 900px) {
  .m { flex: 1 1 30%; padding: 8px 16px 8px 0; border-left: 0; min-width: 0; }
  .m:last-child { padding-right: 0; }
  .m-label { min-height: 2.4em; }
  .links { margin-left: 0; }
  .links a { padding: 6px 0; }
}
@media (max-width: 720px) {
  body { padding-bottom: 28px; }
  .col-num:last-child, td:last-child { display: none; }
  .path-cell { min-width: 180px; }
  #search { min-width: 100%; }
  .group > summary { grid-template-columns: 12px auto 1fr auto; }
  .group-desc { display: none; }
}
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation: none !important; transition: none !important; }
}
</style>
</head>
<body>
<canvas id="field" aria-hidden="true"></canvas>
"##;

const PAGE_FOOT: &str = r##"<footer>
  <span style="display:inline-flex;align-items:center;gap:8px;"><img src="/favicon.svg" alt="" width="16" height="16" style="image-rendering:pixelated;display:block;" />Scraper API — <code>Rust</code> + <code>Laravel Rust</code>. Counters are kept in-process and flushed to Redis every second, so totals survive a restart.</span>
  <span>Auto-refresh 5s · <a href="/api/status">status JSON</a> · <a href="/sitemap.xml">sitemap</a></span>
</footer>
<script>
(function () {
  "use strict";

  var REFRESH_MS = 5000;
  var overallEl = document.getElementById("overall");
  var overallText = document.getElementById("overall-text");
  var updatedEl = document.getElementById("updated");

  var LABELS = { ok: "ok", warn: "warn", error: "error", idle: "idle", stale: "stale" };

  // ── ambient field: a full-bleed drift of dots tinted by the overall health
  // and paced by the request rate. Purely decorative, aria-hidden, and drawn
  // once (no loop) when the user prefers reduced motion.
  (function ambient() {
    var canvas = document.getElementById("field");
    if (!canvas || !canvas.getContext) return;
    var ctx = canvas.getContext("2d");
    if (!ctx) return;
    var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    var W = 0, H = 0, dpr = 1;
    function resize() {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      W = canvas.clientWidth; H = canvas.clientHeight;
      canvas.width = Math.max(1, Math.floor(W * dpr));
      canvas.height = Math.max(1, Math.floor(H * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    }
    window.addEventListener("resize", resize);
    resize();

    var COLORS = {
      ok: [63, 224, 196], warn: [255, 180, 84], error: [255, 107, 122],
      idle: [110, 140, 150], stale: [183, 156, 255]
    };
    var tint = COLORS.idle.slice();
    var load = 0.15;
    var pts = [];
    for (var i = 0; i < 70; i += 1) {
      pts.push({
        x: Math.random(), y: Math.random(), z: Math.random() * 0.8 + 0.2,
        vx: (Math.random() - 0.5) * 0.0006, vy: (Math.random() - 0.5) * 0.0006,
        r: Math.random() * 1.4 + 0.4
      });
    }

    function frame() {
      var speed = 0.35 + load * 1.8;
      ctx.clearRect(0, 0, W, H);
      for (var i = 0; i < pts.length; i += 1) {
        var p = pts[i];
        p.x += p.vx * speed; p.y += p.vy * speed;
        if (p.x < 0) p.x += 1; if (p.x > 1) p.x -= 1;
        if (p.y < 0) p.y += 1; if (p.y > 1) p.y -= 1;
        var sz = Math.max(2, Math.round(p.r * p.z * (1.8 + load * 1.4)));
        var px = Math.round((p.x * W) / 4) * 4;
        var py = Math.round((p.y * H) / 4) * 4;
        ctx.fillStyle = "rgba(" + tint[0] + "," + tint[1] + "," + tint[2] + "," + (0.06 + p.z * 0.12) + ")";
        ctx.fillRect(px, py, sz, sz);
      }
      var glow = ctx.createRadialGradient(W * 0.76, H * 0.14, 0, W * 0.76, H * 0.14, Math.max(W, H) * 0.55);
      glow.addColorStop(0, "rgba(" + tint[0] + "," + tint[1] + "," + tint[2] + ",0.05)");
      glow.addColorStop(1, "rgba(0,0,0,0)");
      ctx.fillStyle = glow;
      ctx.fillRect(0, 0, W, H);
      if (!reduce) window.requestAnimationFrame(frame);
    }
    if (reduce) { frame(); } else { window.requestAnimationFrame(frame); }

    window.__ambient = function (overall, rpm) {
      if (COLORS[overall]) tint = COLORS[overall].slice();
      load = Math.min(1, Math.log(1 + (rpm || 0)) / 5);
    };
  })();

  function pct(fraction) {
    return (fraction * 100).toFixed(2) + "%";
  }

  function duration(secs) {
    var d = Math.floor(secs / 86400);
    var h = Math.floor((secs % 86400) / 3600);
    var m = Math.floor((secs % 3600) / 60);
    var s = secs % 60;
    if (d > 0) return d + "d " + h + "h " + m + "m";
    if (h > 0) return h + "h " + m + "m " + s + "s";
    if (m > 0) return m + "m " + s + "s";
    return s + "s";
  }

  function setText(id, value) {
    var el = document.getElementById(id);
    if (el) el.textContent = value;
  }

  // Sparkline over the trailing-minute series. Drawn as two paths (area + line)
  // in a fixed 600x56 viewBox with `preserveAspectRatio="none"`, so it stretches
  // to whatever width the band has without needing a resize listener.
  var SPARK_W = 600;
  var SPARK_H = 56;
  var SPARK_PAD = 4;

  function renderSpark(series) {
    var line = document.getElementById("spark-line");
    var area = document.getElementById("spark-area");
    if (!line || !area) return;

    if (!series || series.length === 0) {
      line.setAttribute("d", "");
      area.setAttribute("d", "");
      return;
    }

    var peak = 0;
    series.forEach(function (p) { if (p.requests > peak) peak = p.requests; });
    // A flat-zero minute still needs a visible baseline, not a divide by zero.
    var scale = peak > 0 ? peak : 1;
    var step = series.length > 1 ? SPARK_W / (series.length - 1) : SPARK_W;
    var usable = SPARK_H - SPARK_PAD * 2;

    var points = series.map(function (p, i) {
      var x = i * step;
      var y = SPARK_PAD + usable - (p.requests / scale) * usable;
      return [x, y];
    });

    var d = points.map(function (pt, i) {
      return (i === 0 ? "M" : "L") + pt[0].toFixed(1) + " " + pt[1].toFixed(1);
    }).join(" ");

    line.setAttribute("d", d);
    // Close the area down to the baseline so the gradient has something to fill.
    area.setAttribute("d", d + " L" + SPARK_W + " " + SPARK_H + " L0 " + SPARK_H + " Z");
  }

  // Mirrors the server-rendered <td> exactly, including the `data-field` hook,
  // so a row is the same whether it arrived in the HTML or over the poller.
  function makeCell(text, className, field) {
    var td = document.createElement("td");
    td.textContent = text;
    if (className) td.className = className;
    if (field) td.dataset.field = field;
    return td;
  }

  function renderRow(ep) {
    var tr = document.createElement("tr");
    tr.dataset.key = ep.key;
    tr.dataset.health = ep.health;

    var statusTd = document.createElement("td");
    var pill = document.createElement("span");
    pill.className = "pill pill-" + ep.health;
    var dot = document.createElement("span");
    dot.className = "dot";
    pill.appendChild(dot);
    pill.appendChild(document.createTextNode(LABELS[ep.health] || ep.health));
    statusTd.appendChild(pill);
    tr.appendChild(statusTd);

    var methodTd = document.createElement("td");
    var method = document.createElement("span");
    method.className = "method";
    method.textContent = ep.method;
    methodTd.appendChild(method);
    tr.appendChild(methodTd);

    var pathTd = document.createElement("td");
    pathTd.className = "path-cell";
    if (ep.sample) {
      var link = document.createElement("a");
      link.className = "path";
      link.href = ep.sample;
      link.textContent = ep.path;
      pathTd.appendChild(link);
    } else {
      var span = document.createElement("span");
      span.className = "path";
      span.textContent = ep.path;
      pathTd.appendChild(span);
    }
    if (ep.summary) {
      var summary = document.createElement("span");
      summary.className = "summary";
      summary.textContent = ep.summary;
      pathTd.appendChild(summary);
    }
    tr.appendChild(pathTd);

    var called = ep.requests > 0;
    tr.appendChild(makeCell(String(ep.requests), "num", "requests"));
    tr.appendChild(makeCell(called ? pct(ep.error_rate) : "—", "num", "error_rate"));
    // Same shape as the server-rendered cell: bar + number, so a polled row is
    // indistinguishable from one that arrived in the initial HTML.
    var avgTd = document.createElement("td");
    avgTd.className = "num";
    avgTd.dataset.field = "avg";
    if (called) {
      avgTd.dataset.avgMs = String(ep.avg_latency_ms);
      var lat = document.createElement("span");
      lat.className = "lat";
      var bar = document.createElement("span");
      bar.className = ep.avg_latency_ms >= 1500 ? "lat-bar is-slow" : "lat-bar";
      var ratio = ep.max_latency_ms > 0
        ? Math.min(Math.max(ep.avg_latency_ms / ep.max_latency_ms, 0), 1)
        : 0;
      bar.style.width = Math.max(ratio * 34, 2).toFixed(0) + "px";
      lat.appendChild(bar);
      lat.appendChild(document.createTextNode(ep.avg_latency_ms.toFixed(1) + "ms"));
      avgTd.appendChild(lat);
    } else {
      var dashAvg = document.createElement("span");
      dashAvg.className = "muted";
      dashAvg.textContent = "—";
      avgTd.appendChild(dashAvg);
    }
    tr.appendChild(avgTd);
    tr.appendChild(makeCell(called ? ep.max_latency_ms.toFixed(1) + "ms" : "—", "num", "max"));

    var lastTd = document.createElement("td");
    lastTd.className = "num";
    lastTd.dataset.field = "last";
    if (ep.last_status) {
      var code = document.createElement("span");
      code.className = "code code-" + ep.health;
      code.textContent = String(ep.last_status);
      lastTd.appendChild(code);
    } else {
      var dash = document.createElement("span");
      dash.className = "muted";
      dash.textContent = "—";
      lastTd.appendChild(dash);
    }
    tr.appendChild(lastTd);

    return tr;
  }

  // The server renders one <details> per group it knows about. A group can
  // appear later — the `other` group exists only once traffic hits an
  // undocumented route — so the poller builds the shell on demand instead of
  // dropping those rows on the floor.
  function ensureGroup(group) {
    var tbody = document.querySelector('tbody[data-tbody="' + group.tag + '"]');
    if (tbody) return tbody;

    var ledger = document.querySelector("section.ledger");
    if (!ledger) return null;

    var details = document.createElement("details");
    details.className = "group";
    details.open = true;
    details.dataset.tag = group.tag;

    var summary = document.createElement("summary");
    var name = document.createElement("span");
    name.className = "group-name";
    name.textContent = group.tag;
    var desc = document.createElement("span");
    desc.className = "group-desc";
    desc.textContent = group.description || "";
    var badges = document.createElement("span");
    badges.className = "group-badges";
    badges.dataset.groupBadges = group.tag;
    var count = document.createElement("span");
    count.className = "group-count";
    count.dataset.groupCount = group.tag;
    summary.appendChild(name);
    summary.appendChild(desc);
    summary.appendChild(badges);
    summary.appendChild(count);

    var wrap = document.createElement("div");
    wrap.className = "table-wrap";
    var table = document.createElement("table");

    var thead = document.createElement("thead");
    var headRow = document.createElement("tr");
    ["Status", "Method", "Path", "Request", "Error", "Avg ms", "Max ms", "Last"].forEach(function (label, index) {
      var th = document.createElement("th");
      th.textContent = label;
      th.className = index === 0 ? "col-status" : index === 1 ? "col-method" : index === 2 ? "col-path" : "col-num";
      headRow.appendChild(th);
    });
    thead.appendChild(headRow);

    var body = document.createElement("tbody");
    body.dataset.tbody = group.tag;

    table.appendChild(thead);
    table.appendChild(body);
    wrap.appendChild(table);
    details.appendChild(summary);
    details.appendChild(wrap);
    ledger.appendChild(details);

    return body;
  }

  function applyFilters() {
    var query = (document.getElementById("search").value || "").toLowerCase().trim();
    var active = document.querySelector(".filter.active");
    var filter = active ? active.dataset.filter : "all";

    document.querySelectorAll("tr[data-key]").forEach(function (row) {
      var matchesText = !query || row.dataset.key.toLowerCase().indexOf(query) !== -1 ||
        row.textContent.toLowerCase().indexOf(query) !== -1;
      var matchesFilter = filter === "all" || row.dataset.health === filter;
      row.classList.toggle("hidden", !(matchesText && matchesFilter));
    });

    document.querySelectorAll("details.group").forEach(function (group) {
      var rows = group.querySelectorAll("tr[data-key]");
      var visible = group.querySelectorAll("tr[data-key]:not(.hidden)").length;
      group.style.display = rows.length > 0 && visible === 0 ? "none" : "";
    });
  }

  function refresh() {
    fetch("/api/status", { headers: { accept: "application/json" }, cache: "no-store" })
      .then(function (res) { return res.ok ? res.json() : null; })
      .then(function (data) {
        if (!data) return;

        setText("stat-total", String(data.stats.requests_total));
        setText("stat-rpm", String(data.stats.requests_last_minute));
        setText("stat-inflight", String(data.stats.in_flight));
        setText("stat-errors", pct(data.stats.error_rate));
        setText("stat-error-detail",
          data.stats.ok + " ok · " + data.stats.client_errors + " 4xx · " +
          data.stats.server_errors + " 5xx");
        setText("stat-endpoints", String(data.counts.total));
        var tally = [data.counts.ok + " ok"];
        [["warn", data.counts.warn], ["error", data.counts.error],
         ["stale", data.counts.stale], ["idle", data.counts.idle]].forEach(function (pair) {
          if (pair[1] > 0) tally.push(pair[1] + " " + pair[0]);
        });
        setText("stat-endpoint-detail",
          tally.join(" · ") + " · of " + data.service.documented_operations + " documented");
        setText("uptime", duration(data.service.uptime_secs));
        setText("persistence", data.persistence === "redis" ? "persisted in Redis" : "in-process");

        if (window.__ambient) window.__ambient(data.overall, data.stats.requests_last_minute);

        if (data.throughput) {
          renderSpark(data.throughput);
          var peak = 0;
          var total = 0;
          data.throughput.forEach(function (p) {
            total += p.requests;
            if (p.requests > peak) peak = p.requests;
          });
          setText("pulse-peak", String(peak));
          setText("pulse-total", String(total));
        }

        if (overallEl) {
          overallEl.className = "verdict overall-" + data.overall;
        }
        if (overallText) {
          overallText.textContent = data.overall === "ok" ? "All endpoints healthy"
            : data.overall === "warn" ? "Some endpoints are rejecting requests"
            : data.overall === "error" ? "An endpoint is failing"
            : data.overall === "stale" ? "Last observation is old"
            : "Waiting for the first request";
        }
        if (updatedEl) {
          var when = new Date(data.generated_at_ms);
          updatedEl.textContent = when.toLocaleTimeString("id-ID");
        }

        var coldStart = document.getElementById("cold-start");
        if (coldStart) coldStart.hidden = !data.cold_start;

        data.groups.forEach(function (group) {
          var tbody = ensureGroup(group);
          if (!tbody) return;
          tbody.replaceChildren();
          group.endpoints.forEach(function (ep) { tbody.appendChild(renderRow(ep)); });
          var countEl = document.querySelector('[data-group-count="' + group.tag + '"]');
          if (countEl) countEl.textContent = group.endpoints.length + (group.endpoints.length === 1 ? " endpoint" : " endpoints");

          // Rebuild the health badges: a group can gain its first failure after
          // the page loaded, and a stale badge would hide it.
          var badgesEl = document.querySelector('[data-group-badges="' + group.tag + '"]');
          if (badgesEl) {
            var tally = { error: 0, warn: 0, stale: 0 };
            group.endpoints.forEach(function (ep) {
              if (tally[ep.health] !== undefined) tally[ep.health] += 1;
            });
            badgesEl.replaceChildren();
            ["error", "warn", "stale"].forEach(function (kind) {
              if (tally[kind] > 0) {
                var badge = document.createElement("span");
                badge.className = "gbadge gbadge-" + kind;
                badge.textContent = String(tally[kind]);
                badgesEl.appendChild(badge);
              }
            });
          }
        });

        applyFilters();
      })
      .catch(function () { /* keep the last good snapshot on screen */ });
  }

  var search = document.getElementById("search");
  if (search) search.addEventListener("input", applyFilters);

  document.querySelectorAll(".filter").forEach(function (button) {
    button.addEventListener("click", function () {
      document.querySelectorAll(".filter").forEach(function (other) {
        other.classList.remove("active");
      });
      button.classList.add("active");
      applyFilters();
    });
  });

  // Poll only while the tab is visible: a background tab refreshing every 5s
  // is pure noise in the numbers it is reading.
  var timer = null;
  function start() {
    if (timer) return;
    timer = setInterval(refresh, REFRESH_MS);
  }
  function stop() {
    if (timer) { clearInterval(timer); timer = null; }
  }
  document.addEventListener("visibilitychange", function () {
    if (document.hidden) { stop(); } else { start(); refresh(); }
  });
  start();
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::snapshot::snapshot as build_snapshot;
    use super::*;

    #[test]
    fn escaping_neutralises_markup() {
        assert_eq!(
            escape_html(r#"<script>alert("x")</script>"#),
            "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;"
        );
    }

    #[test]
    fn the_page_is_entirely_in_english() {
        // The dashboard is public-facing, so its copy is English. This guards
        // against a stray Indonesian string creeping back in during a redesign:
        // it checks the rendered page, not the source, so a value that only
        // reaches the HTML through a helper is covered too.
        let html = render_page(&build_snapshot());
        let mut checked = 0;
        for word in [
            "sejak",
            "Semua",
            "aktif",
            "tersimpan",
            "diperbarui",
            "baru saja",
            "Menunggu",
            "Sebagian",
            "Trafik",
            "puncak",
            "diproses",
            "Belum ada",
            "dihitung",
            "dipantau",
            "tersedia",
            "Cari ",
            "detik",
            "menit",
            "dan ",
            "untuk ",
            "yang ",
        ] {
            checked += 1;
            assert!(
                !html.contains(word),
                "rendered page still contains Indonesian text `{word}`"
            );
        }
        assert!(checked >= 20, "the guard should cover a real word list");

        // The document language must match the copy.
        assert!(html.contains(r#"<html lang="en">"#), "lang should be `en`");

        // The <title> is easy to miss because it is not body text, and it is
        // what a browser tab and a search result show.
        let title = html
            .split("<title>")
            .nth(1)
            .and_then(|rest| rest.split("</title>").next())
            .unwrap_or_default();
        assert!(!title.is_empty(), "the page needs a <title>");
        assert!(
            !title.contains("Statistik"),
            "the <title> is still Indonesian: {title}"
        );
    }

    #[test]
    fn page_markup_is_structurally_balanced() -> Result<(), Box<dyn std::error::Error>> {
        // Regression: a bulk CSS replacement once dropped the opening `<style>`
        // tag, so every rule was served as visible body text. Nothing failed,
        // because no test looked at the document's structure.
        let html = render_page(&build_snapshot());

        for tag in [
            "html", "head", "body", "style", "script", "header", "footer",
        ] {
            // Match `<tag>`/`<tag ` exactly: a bare `<head` would also match
            // `<header>`, and `<style` would match nothing useful here.
            let open = html.matches(&format!("<{tag}>")).count()
                + html.matches(&format!("<{tag} ")).count();
            let close = html.matches(&format!("</{tag}>")).count();
            assert_eq!(
                open, close,
                "unbalanced <{tag}>: {open} open, {close} close"
            );
            assert!(open > 0, "<{tag}> is missing entirely");
        }

        // CSS must be inside a <style> element, not loose in the body.
        let style_open = html.find("<style>").ok_or("opening <style> tag")?;
        let style_close = html.find("</style>").ok_or("closing </style> tag")?;
        let body = html.find("<body>").ok_or("body tag")?;
        assert!(
            style_open < style_close && style_close < body,
            "the stylesheet must sit inside <head>, before <body>"
        );

        // And the page must not leak CSS at the start of the body.
        let body_text = &html[body..];
        assert!(
            !body_text.starts_with("<body>\n:root"),
            "CSS variables are being rendered as page text"
        );
        Ok(())
    }

    #[test]
    fn sparkline_paths_stay_valid_for_edge_cases() {
        // No data at all must not produce a path, and must not divide by zero.
        let (line, area) = spark_paths(&[]);
        assert!(line.is_empty());
        assert!(area.is_empty());

        // A completely idle minute: peak is 0, so the scale falls back to 1 and
        // the line sits flat on the baseline rather than vanishing.
        let idle: Vec<ThroughputPoint> = (0..60)
            .map(|t| ThroughputPoint { t, requests: 0 })
            .collect();
        let (line, area) = spark_paths(&idle);
        assert!(line.starts_with('M'));
        assert!(!line.contains("NaN"), "idle series produced NaN: {line}");
        assert!(area.ends_with('Z'));

        // A real spike must move the line off the baseline.
        let mut spiky = idle.clone();
        spiky[30].requests = 10;
        let (line, _) = spark_paths(&spiky);
        assert!(line.starts_with('M'));
        assert!(!line.contains("NaN"));
        // The spike's y is above the baseline, so the path is not a single y.
        let ys: Vec<&str> = line.split(' ').skip(1).step_by(2).collect();
        assert!(
            ys.iter().any(|y| *y != ys[0]),
            "a spike should change the y coordinate"
        );
    }

    #[test]
    fn latency_cell_scales_and_flags_slow_endpoints() {
        // A fast call inside a fast endpoint: small bar, no slow flag.
        let fast = latency_cell(10.0, 20.0);
        assert!(fast.contains("10.0ms"));
        assert!(!fast.contains("is-slow"));
        assert!(fast.contains("width:17px"), "half of 34px: {fast}");

        // Past the slow threshold the bar turns amber regardless of ratio.
        let slow = latency_cell(2000.0, 2000.0);
        assert!(slow.contains("is-slow"));

        // A zero max must not divide by zero or produce NaN in the style.
        let degenerate = latency_cell(5.0, 0.0);
        assert!(!degenerate.contains("NaN"));
        assert!(
            degenerate.contains("width:2px"),
            "floor width: {degenerate}"
        );
    }

    #[test]
    fn homepage_renders_without_a_single_request() {
        let html = render_page(&build_snapshot());
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("Monitor per endpoint"));
        assert!(html.contains("data-tbody=\"anime\""));
        assert!(html.contains("/api/status"));
    }
}
