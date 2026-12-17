# scraper — Migration Plan to Laravel Rust (Single Crate)

Status: planned — no implementation started
Reference implementations: `TeleUploader`, `GitFerrum`, `GMW` (all single-crate Laravel Rust apps)

## 1. Objective

Migrate `scraper` from its current Cargo workspace monorepo (`apps/scraper-service` library +
`apps/gateway` binary, raw Axum + custom plugin framework + mytheclipse stack) to **one Laravel
Rust application crate at the repository root**, following the same conventions as TeleUploader,
GitFerrum and GMW:

- one `Cargo.toml` at the repository root, `[package] name = "scraper"`, `[lib] name = "app"`,
  one binary `scraper`;
- `laravel-rust` is the application framework (routing, handlers, validation, middleware,
  config, cache, Redis, logging/tracing, lifecycle) instead of hand-wired Axum bootstrap;
- the `apps/` workspace directory disappears; no second crate, no second web application;
- the existing public API surface and wire contracts are preserved exactly.

### Success criteria

1. Repository root is a single Rust package with `src/main.rs` + `src/app.rs`, `laravel-rust`
   `0.3.x`, Rust `1.99+`, edition `2024`, and no `[workspace]` / `apps/` members.
2. All **83 registered endpoints** across the 11 feature groups remain reachable at the same
   paths, with the same methods, query parameters, status codes, response envelopes and JSON
   field shapes.
3. The service still provides `/health`, `/`, `/api/status`, `/favicon.svg`, `/favicon.ico`,
   `/docs`, `/api-docs/openapi.json` and `/file/yt_merge/{filename}` with the same observable
   behavior.
4. Redis-backed cache and status persistence keep working with the existing key format
   (`scraper:status:*`), and the service still degrades gracefully when Redis is unavailable.
5. CI gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `cargo build --release --locked`, `laravel route:list`/`cargo run -- route:list`), the
   container build, and the artifact-based systemd deploy all pass on the migrated tree.
6. No `mytheclipse*`, `sea-orm`, `inventory`, `zod-rs` or custom workspace bootstrap code
   remains in the final tree (unless a Phase 0 gate explicitly records why a piece must stay).

### Non-goals (do not do as part of this migration)

- Do not introduce PHP Laravel.
- Do not create a new Cargo workspace, `apps/` directory, microservice split or second binary.
- Do not change public API behavior, add authentication, or add rate limiting that is not
  active today. (The existing rate-limit middleware is not mounted; do not silently start
  enforcing limits.)
- Do not introduce an Inertia/React frontend. TeleUploader, GitFerrum and GMW have interactive
  dashboards; scraper's only web page is the server-rendered status homepage. Its Laravel Rust
  equivalent is a MiniJinja view (`resources/views/home.html`), not a new SPA. Adding Inertia
  later is a separate product scope.
- Do not rewrite the scraping/parsing logic (HTML parsers, repositories, use cases, proxy
  chain, subprocess integrations). Port the surrounding framework plumbing only.
- Do not remove runtime files, scripts, or hard-coded fallbacks until an audit proves they are
  unused.

---

## 2. Current State (Baseline)

### 2.1 Repository / build

- Root `Cargo.toml` is a **workspace**:
  - `apps/scraper-service` — library `scraper_service`, all application code;
  - `apps/gateway` — binary `scraper`, `mimalloc` global allocator + `Application::build().run()`.
- `package.json` exists only for `lefthook` and `scripts/bump-version.mjs` (no frontend).
  `bun.lock` is present while the other Laravel Rust repos use `npm` + `package-lock.json`.
- Version is stored in `[workspace.package]` and `package.json`, bumped by the pre-push hook
  (`scripts/bump-version.mjs`), which explicitly parses `[workspace.package]`.
- `.github/workflows/deploy.yml` tests, builds `target/release/scraper`, packages it with
  `scrape_media.py`, uploads an artifact, and the VPS pulls and activates it via
  `scripts/deploy-direct.sh` (systemd unit `scraper`, port `4091`, health check `/health`).
- `.github/workflows/release.yml` validates the tag against `[workspace.package]` and
  `package.json`, then builds the GHCR image from `Dockerfile`.

### 2.2 Runtime stack in `apps/scraper-service`

| Concern | Current implementation |
| --- | --- |
| HTTP server | raw `axum = 0.8.9`, `tower-http` compression + permissive CORS |
| Routing | `inventory` endpoint plugins: each endpoint file calls `endpoint_plugin!` and registers its own route, OpenAPI path and telemetry entry |
| OpenAPI / docs | `utoipa 6` + `utoipa-swagger-ui 10`; `/api-docs/openapi.json`, `/docs` |
| Request validation | `zod-rs` derive + custom `ValidatedRequest` trait |
| Errors / envelope | custom `AppError` (`IntoResponse`) returning `{"success": false, "message": ...}` with 400/404/502/500 mapping |
| Config | custom `LazyLock<AppConfig>` loading `.env`, `config/*.toml`, `APP_*` env vars and legacy `DATABASE_URL` / `JWT_SECRET` / `REDIS_URL` |
| Database | `sea-orm 2` connection only; `bootstrap/setup::init` is a no-op; **no tables or queries exist** |
| Cache | custom `Cache` over native `redis` connection manager + in-memory L1 (`mytheclipse-cache`) |
| Redis | raw `redis 1.8` multiplexed `ConnectionManager`, 3s timeouts, optional/unreachable-tolerant, dashboard status hashes on `scraper:status:*` |
| Background work | `mytheclipse::cron` daily 02:00 UTC trigger + `mytheclipse-queue` in-process queue/worker; the only job is a log-only cache-repair sentinel |
| Events | `mytheclipse-event` typed in-memory event bus; module defines only unused `UserRegistered` / `Login` / `OrderCreated` types |
| Observability | `mytheclipse-tracing`, custom request-ID middleware (unmounted), per-endpoint route-template counters with Redis write-behind (`status_store`), OTLP metrics middleware (`opentelemetry 0.33`) |
| Shutdown / panic | `mytheclipse::shutdown` graceful shutdown (20s drain), `PanicTracker`, `mimalloc` in gateway |
| External tools | download feature shells out to `yt-dlp`, `pinterest-dl`, and `python3 scrape_media.py` (Playwright fallback); paths are partly hard-coded under `/home/code/...`; merged files read from `/var/lib/scraper/uploads/yt_merge` |
| HTML homepage | server-rendered from `format!` string functions in `features/dashboard/homepage.rs` |

### 2.3 Public surface (83 endpoints)

| Feature group | Endpoints | Notes |
| --- | ---: | --- |
| `health` | 1 | `GET /health` |
| `dashboard` | 4 | `GET /`, `GET /api/status`, favicons |
| `anime` | 11 | Otakudesu scraper |
| `anime2` | 11 | Alqanime scraper |
| `komik` | 11 | Comic scraper |
| `download` | 25 | 23 platform downloaders + `detect_platform` + `/file/yt_merge/{filename}` |
| `image` | 2 | brat static + animated (raw PNG/GIF bytes) |
| `misc` | 4 | currency, gold price, BCA rate, server info |
| `search` | 5 | BMKG, prayer times, weather, YouTube, Google |
| `stalk` | 3 | GitHub, YouTube, Twitter profiles |
| `tools` | 6 | WHOIS, IP lookup, TinyURL, resi tracking, hosting check, market price |
| **Total** | **83** | |

Existing test suites: `wire_contract` (7 golden JSON fixtures), `status_dashboard`, `zod_requests`,
`plugin_registration`, `read_through`, `redis_backend` (ignored live-Redis), `foster_parenting`
(parser), `infra_round2` (mytheclipse infrastructure). CI asserts at least one passing test.

### 2.4 Dead / unmounted code to account for (do not port by reflex)

- `core/middleware_ratelimit.rs` — never mounted in `build_router()`.
- `core/middleware_logging.rs`, `observability/request_id.rs` — never mounted.
- `events/bus.rs` — no producer or consumer.
- `bootstrap/setup.rs` — no-op schema init.
- `MINIO_*` config and `SmtpConfig` — parsed/defined but unused by handlers.
- `JWT_SECRET` — required by `AppConfig::load` but unused.
- `ecosystem.config.cjs`, `scripts/migrate.sh`, `scripts/release-notes-writer.cjs`,
  `check_image_cache_db.sh`, `stalk_tiktok.py` — audit before removing.

---

## 3. Target State

### 3.1 Package

- Root `Cargo.toml`:

```toml
[package]
name = "scraper"
version = "<current>"
edition = "2024"
rust-version = "1.99"
publish = false

[lib]
name = "app"

[dependencies]
laravel-rust = { version = "0.3", default-features = false, features = ["minijinja", "redis", "opentelemetry"] }
# domain deps kept: reqwest, scraper (html5ever), regex, rayon, url, aes/cipher, chrono, uuid, ...
```

- Phase 0 must verify the exact feature set compiles and boots. If `default-features = false`
  or omitting the database feature breaks the framework, fall back to the reference-repo setup:
  `laravel-rust = { version = "0.3", features = ["database-postgres", "redis", "opentelemetry"] }`
  with a lazy pool and no migrations (the scraper has no domain tables). Record the chosen
  feature set in this plan before Phase 2 ends.
- Keep `mimalloc` as the workspace-level global allocator in `src/main.rs`, matching
  TeleUploader / GitFerrum / GMW.
- No SeaORM, no `mytheclipse*`, no `inventory`.

### 3.2 Directory layout (Laravel Rust conventions)

```text
scraper/
├── Cargo.toml / Cargo.lock
├── build.rs                       # only if migrations/schema dirs are introduced
├── package.json / package-lock.json
├── lefthook.yml
├── Dockerfile / .dockerignore
├── scripts/                       # deploy-direct.sh, bump-version.mjs, ...
├── scrape_media.py
├── .env.example
├── database/                      # only if a migration/table is actually added (likely empty/omitted)
├── resources/
│   └── views/home.html            # MiniJinja homepage template
├── public/                        # static assets (favicons if served as files)
├── src/
│   ├── main.rs                    # mimalloc + app::configure().run()
│   ├── lib.rs                     # pub mod app, config, routes, http, features, services, support, testing
│   ├── app.rs                     # Application::configure(): routing, middleware, services, ticks
│   ├── config/
│   │   ├── mod.rs
│   │   ├── server.rs              # bind port (default 4091), APP_BASE_PATH alignment
│   │   ├── cors.rs                # permissive CORS on all routes (matching today)
│   │   ├── cache.rs               # redis/memory failover store configuration
│   │   ├── redis.rs               # REDIS_URL + legacy HOST/PORT/PASSWORD support
│   │   └── scraper.rs             # environment, log, OTEL, status staleness, script/process paths
│   ├── routes/
│   │   ├── mod.rs
│   │   ├── api.rs                 # explicit route registration grouped per feature
│   │   ├── web.rs                 # homepage / dashboard / favicon routes
│   │   └── catalog.rs             # endpoint metadata feeding OpenAPI + status dashboard
│   ├── http/
│   │   ├── mod.rs
│   │   ├── handlers/              # thin handlers, grouped by feature
│   │   │   ├── health.rs
│   │   │   ├── dashboard/...
│   │   │   ├── anime/... anime2/... komik/...
│   │   │   ├── download/...
│   │   │   ├── image.rs / misc.rs / search.rs / stalk.rs / tools.rs
│   │   └── middleware/
│   │       ├── mod.rs
│   │       └── telemetry.rs       # per-route-template counters + OTel
│   ├── features/                  # existing domain/scraping code stays here, one folder per feature
│   │   ├── anime/{model,parser,repository,use_cases,urls,model...}.rs
│   │   ├── anime2/...
│   │   ├── komik/...
│   │   ├── download/{model,types,platform,scrapers/,use_cases,wiring}.rs
│   │   ├── image/repository.rs
│   │   ├── misc/repository.rs
│   │   ├── search/repository.rs
│   │   ├── stalk/repository.rs
│   │   └── tools/repository.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── status_store.rs        # Redis status hashes + write-behind flush
│   │   ├── telemetry.rs           # route-template counters, snapshot, Health
│   │   ├── openapi.rs             # merged OpenAPI document
│   │   ├── process.rs             # yt-dlp / pinterest-dl / python subprocess wrappers
│   │   └── cache.rs               # thin adapter over laravel::cache (if needed for parity)
│   ├── support/
│   │   ├── mod.rs
│   │   ├── errors.rs              # AppError implementing laravel::Status / IntoResponse mapping
│   │   ├── api_response.rs
│   │   ├── pagination.rs
│   │   ├── listing_card.rs
│   │   ├── text.rs
│   │   └── validation.rs          # shared query helpers if still needed
│   ├── console/mod.rs             # commands/schedule only if actually used
│   └── testing.rs                 # app::testing::create/configure for #[laravel::test]
└── tests/                         # ported test suites + fixtures/wire/*.json
```

Notes:

- Feature isolation stays: scraping/parsing/use cases remain under `src/features/<name>/`.
  Only the HTTP adapter layer moves into `src/http/handlers/<name>/`; handlers stay thin
  (extract + validate + call use case + return response).
- `src/core/` is dismantled: framework-replaced pieces are deleted; domain-agnostic runtime
  pieces move to `src/services/`; pure helpers move to `src/support/`.
- `routes/api.rs` is the single mount point (framework convention). Per-feature route functions
  keep route registration local and readable, while `routes/catalog.rs` owns the per-endpoint
  metadata used by OpenAPI and the status dashboard; a parity test guarantees no drift.

---

## 4. Mandatory Architecture Constraints

1. **One crate, one application**: root package, `[lib] name = "app"`, single `scraper` binary.
   Delete `apps/` after flattening. No workspace, no second binary crate, no separate service.
2. **Laravel Rust owns the lifecycle**: `Application::configure().run()`, typed config sections,
   framework routing/handlers/middleware, framework Redis/cache/logging/tracing, framework
   test harness (`#[laravel::test]`).
3. **No framework reimplementation**: do not keep a parallel custom router, config loader,
   Redis connection manager, cache trait, shutdown manager, rate limiter, or in-memory queue
   when the framework has a supported replacement. Keep domain scraping code and third-party
   low-level crates (`reqwest`, `scraper`, `rayon`, etc.) where the framework is not a
   replacement for the capability.
4. **Wire compatibility is a hard gate**: same URLs, query keys, status codes, envelopes,
   JSON field names/order-insensitive equality, `Cache-Control: no-store` on dashboard, HTML
   markers (`<!doctype html>`, `Monitor per endpoint`, `data-key="GET /api/anime/detail/{slug}"`,
   favicon link), OpenAPI document coverage of all mounted routes.
5. **Read the crate's own docs for the pinned `laravel-rust` version before coding** (the
   `docs/` bundled in `~/.cargo/registry/src/*/laravel-rust-0.3.*/docs/`). Do not code framework
   APIs from memory; beta APIs move between 0.3.x releases.
6. **No silent behavior changes**: env var renames, validation status changes, CORS scope
   changes, or rate-limit activation must be called out and tested; preserve legacy names
   wherever production may still set them.
7. **Do not delete runtime assets until audited**: `scrape_media.py`, external binaries, upload
   directories and deploy scripts are part of production behavior.

---

## 5. Stack Mapping

| Current | Target | Notes |
| --- | --- | --- |
| Cargo workspace, `apps/scraper-service` + `apps/gateway` | Root single package `scraper`, `[lib] name = "app"`, `src/main.rs` | Phase 1; mechanical first |
| Raw Axum bootstrap (`bootstrap/mod.rs`) | `src/app.rs` + `Application::configure()` | Framework routing, middleware, lifecycle, graceful shutdown |
| `inventory` + `endpoint_plugin!` self-registration | Explicit routes in `src/routes/api.rs` + per-feature route modules | Remove `core/plugin.rs`; preserve one-declaration guarantee via route/catalog parity test |
| `utoipa` + `utoipa-swagger-ui` | Keep `utoipa` path/schema metadata for the document; serve `/api-docs/openapi.json` and `/docs` via framework handlers | `/docs` may be a Swagger UI page pointing at the JSON if embedded assets are not carried over; assert the JSON contract and all 83 operations |
| `zod-rs` + `ValidatedRequest` | `#[laravel::input]` / `#[laravel::query]` + `#[validate(anyone, ...)]` | Must preserve legacy validation result: 400 + `{"success":false,"message":"Invalid request:..."}` via custom error renderer (framework default 422/redirect must not leak) |
| Custom `AppError` + `IntoResponse` | Custom error type implementing laravel-rust's status trait + `with_errors` renderer | Map `NotFound`→404, `BadRequest`→400, `ScraperError`→502, `Database/Internal`→500 with generic message; log cause |
| `LazyLock<AppConfig>` + TOML merge + `APP_*` env | `#[config::section]` files in `src/config/` | Accept legacy env names (`SERVER_PORT`, `PORT`, `REDIS_URL`, `APP_*`, etc.); drop unused fields after audit |
| SeaORM optional connection + no-op init | Remove SeaORM; use framework database feature only if Phase 0 proves it is needed | No tables exist; do not add migrations for nonexistent data |
| Native `redis` + custom L1 cache (`mytheclipse-cache`) | `laravel::redis` + `laravel::cache` (`redis` store, failover to `memory` if behavior matches) | Verify failover semantics in Phase 0; preserve best-effort degradation when Redis is down and preserve key/status hash formats |
| `mytheclipse` (cron, shutdown, panic tracker, RateLimiter, runtime_auto), `mytheclipse-queue`, `mytheclipse-event`, `mytheclipse-tracing` | Framework lifecycle/logging/tracing, `with_ticks`, `laravel::time` / schedule, framework events if needed | Delete unused event bus, custom limiter, custom queue, custom shutdown/panic plumbing |
| OTLP metrics (`opentelemetry 0.33`) + middleware | `laravel-rust` `opentelemetry` feature / framework tracing, plus route-template telemetry middleware | Keep OTLP env vars and emitted metric semantics documented; verify feature wiring in Phase 0 |
| Per-endpoint telemetry + `status_store` | Port counters/snapshot to `src/services/telemetry.rs` + framework middleware; Redis persistence via `laravel::redis` | Preserve `statistik tersimpan di Redis` / `in-process` persistence reporting, route templates, dashboard-path exclusion, staleness window |
| `format!`-built homepage | `resources/views/home.html` MiniJinja view rendered with a serialized snapshot | Ship `resources/views` and set `APP_BASE_PATH` at deploy (same pattern as TeleUploader); keep inline script/CSS behavior and `Cache-Control: no-store` |
| Favicons generated in handlers | Handlers or `public/` files | Keep `/favicon.svg` / `/favicon.ico` responses and HTML declaration |
| Daily cron + in-memory queue sentinel | Framework `with_ticks` (single-process, UTC 02:00 gate, overlap guard) or `#[schedule::tasks]` + job if a worker process is intentionally added | Current job is a log-only no-op; do not add a required queue worker just to preserve a sentinel. Decide in Phase 0 and document |
| `tokio::process::Command` helpers for yt-dlp / Playwright / pinterest-dl | `laravel::process::Process` or a singleton service wrapping the same commands | No shell interpolation for untrusted URLs; configurable binary/script paths with legacy fallbacks; tests with `process::fake()` |
| `dotenvy` | Framework `Env` / `.env` loading | Remove manual dotenv loading |
| `package.json` + `bun.lock` | `package.json` + `package-lock.json` (npm), matching the reference repos | Only for `lefthook` and version bump (no frontend dependencies) |
| Version in `[workspace.package]` + `package.json` | Version in root `[package]` + `package.json` | Update `scripts/bump-version.mjs`, `release.yml` validation and README |
| CI workspace flags (`--workspace`) | Single-package cargo commands (`cargo clippy --all-targets`, `cargo test`, etc.) | Update `lefthook.yml`, `scripts/pre-build-lint.sh`, `.github/workflows/*` |

---

## 6. Configuration / Environment Compatibility

Phase 0 must audit the live production unit and `.env`/secrets usage, then record every variable
in `.env.example` and `src/config/`. Target behavior:

| Variable(s) | Current behavior | Migration rule |
| --- | --- | --- |
| `DATABASE_URL` | Required by custom config; connection failure non-fatal; no queries | Keep accepted; document whether framework DB feature is enabled. Do not make boot depend on reachability. |
| `JWT_SECRET` | Required but unused | Stop requiring it; keep documented as retired after deploy audit confirms nothing else reads it. |
| `REDIS_URL`, `REDIS_HOST`, `REDIS_PORT`, `REDIS_PASSWORD` | URL wins; host/port/password fallback | Map into `config/redis.rs`; preserve fallback and optional/unreachable behavior. |
| `SERVER_PORT` / `PORT` | `server_port` default `4091` (`APP_SERVER_PORT` override) | Preserve default `4091`; accept legacy names explicitly per TeleUploader's `server.rs` pattern. |
| `RUN_MODE`, `APP_ENVIRONMENT`, config TOML | `RUN_MODE` selects `config/*.toml`; `environment` field reported in dashboard | Replace custom TOML merge with typed sections; keep `environment` value source compatible or document deliberate change. |
| `CORS_ORIGINS` | Parsed but `build_router()` uses `CorsLayer::permissive()` | Keep permissive CORS on **all** routes, including non-`/api` paths (`/download`, `/tool`, ...); configure `config/cors.rs` or a global layer to match. |
| `LOG_LEVEL`, `RUST_LOG` | tracing filter (`warn,html5ever=error` default) | Map to framework logging config; preserve `html5ever=error` noise suppression. |
| `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_SERVICE_NAME`, `OTEL_METRICS_EXPORT_INTERVAL` | OTLP metrics optional; disabled when endpoint unset | Keep exact names; verify framework `opentelemetry` feature honors them. |
| `STATUS_STALE_AFTER_SECS` | Dashboard staleness default 3600s | Keep in `config/scraper.rs`. |
| `SCRAPER_SCRIPT_DIR` | Extra directory to find `scrape_media.py` | Keep in `config/scraper.rs`; also keep executable-dir fallback. |
| `MINIO_*`, `SMTP_*`, `APP_URLS__SITE_URL` | Defined but unused/not read by handlers | Audit; remove from required config, keep in docs only if ops still sets them. |
| `APP_KEY` (framework) | Not present today | Required only if framework features demand it; generate/document via `.env.example`; never commit a secret. |
| `APP_BASE_PATH` (framework) | Not present today | Needed for `resources/views`/`public` resolution; set in systemd/deploy (see Phase 6). |

Rule: no production env var may silently stop working. Accept legacy spellings in the typed
config sections, and prefer framework defaults only after checking the current value.

---

## 7. Phased Roadmap

Work happens on a dedicated branch (e.g. `feat/laravel-rust-migration`) so `main` remains
deployable; merge only when the full parity suite is green. Every phase records commands run
and evidence in the PR/commit description; do not mark a gate passed without real output.

### Phase 0 — Baseline, Contract Freeze, Framework Validation

Tasks:

1. Record baseline: Rust version, `cargo test --locked --all-features` test count, `cargo build
   --release --locked` binary links (`ldd`), and the exact 83-route list + merged OpenAPI JSON
   saved as a fixture under `tests/fixtures/` for later parity checks.
2. Audit every environment variable used in production (systemd unit/drop-in, compose/deploy
   files, `.env` shape) and list the exact names the running service reads.
3. Inspect the pinned `laravel-rust 0.3.x` crate docs (`docs/` in the registry source) and the
   reference repos' `Cargo.toml` / `src/app.rs` / `src/config/` / `src/testing.rs`.
4. Spike/verify the framework capabilities this migration depends on:
   - custom error type + renderer for the legacy JSON envelope and status mapping, including
     validation failures returning 400 (not framework 422/redirect);
   - query-input extraction/validation for GET endpoints with optional fields (the majority of
     the 83 endpoints), and whether raw request access is needed for uncommon params;
   - route/catalog introspection or the chosen metadata mechanism for OpenAPI + status dashboard
     without `inventory`;
   - middleware order and matched-route-template access for telemetry (including 404/unmatched
     requests and dashboard-path exclusion);
   - permissive CORS on root-level routes + compression layer parity (`gzip`/`br`/`zstd`);
   - cache failover/Redis failure semantics vs current best-effort cache;
   - `opentelemetry` feature behavior against existing `OTEL_*` env vars;
   - whether the app compiles/boots without `database-postgres`; verify lazy DB behavior if
     the feature is required;
   - `resources/views` resolution and `APP_BASE_PATH` requirements for deploy;
   - framework graceful shutdown/panic handling compared with current 20s drain + `PanicTracker`;
   - `with_ticks` behavior in server vs worker processes for the daily task.
5. Decide and record: framework feature set, OpenAPI/catalog strategy, validation/error parity
   strategy, background-task mechanism (ticks vs schedule+job), and package manager (`npm`).

Deliverables: baseline fixture + route inventory, env audit, `docs/migration-notes.md` (or notes
in this plan), verified spike results.

Exit criteria: every capability above has a verified answer with a citation to the pinned docs
or a runnable spike; no unverified framework assumption remains before Phase 2.

### Phase 1 — Flatten the Workspace into a Single Crate (behavior unchanged)

Goal: remove the monorepo with minimal code-logic change, while still running the current Axum
implementation. This isolates mechanical churn from framework porting.

Tasks:

1. Move `apps/scraper-service/src/**` to root `src/**`; move `apps/gateway/src/main.rs` logic
   to root `src/main.rs`; delete `apps/`.
2. Replace root `Cargo.toml` with a `[package]` manifest (`name = "scraper"`, `[lib] name =
   "app"`, edition 2024, `rust-version = "1.99"`, `publish = false`), move lints/profiles to
   the root package, and keep the binary target `scraper`.
3. Rename library imports in source/tests from `scraper_service::` to `app::`; keep module paths
   intact for now. Update `CARGO_MANIFEST_DIR`-relative fixture paths.
4. Update `Dockerfile` (single-crate fetch stub, copy root sources), `.github/workflows/*`
   (remove `--workspace` / `-p scraper-service` flags; build `--bin scraper`), `lefthook.yml`
   and `scripts/pre-build-lint.sh` / `scripts/auto-lint.sh`.
5. Update `scripts/bump-version.mjs` to read/write root `[package] version`, keep
   `package.json` in sync, regenerate `Cargo.lock`; update `release.yml` version validation.
   Switch to `package-lock.json` via npm and remove `bun.lock` (verify no bun-specific scripts
   remain).
6. Update README references to the old workspace layout that are no longer true; leave the
   architecture rewrite for Phase 6.

Exit criteria: single crate at root; `cargo fmt --check`, `cargo clippy --all-targets --locked
-- -D warnings`, `cargo test --locked` all pass with the same count as baseline; `cargo build
--release --locked --bin scraper` works; Docker build still succeeds; bump script dry-run on a
scratch clone produces the same commit shape with root `[package]`.

### Phase 2 — Laravel Rust Runtime Skeleton

Tasks:

1. Add `laravel-rust` with the Phase 0 feature set; remove `mytheclipse*`, `sea-orm` and
   bootstrap-only dependencies as their replacements land.
2. Create `src/lib.rs`, `src/app.rs`, `src/main.rs` (`mimalloc` + `app::configure().run()`),
   `src/config/` sections, `src/http/mod.rs`, `src/routes/{mod.rs,web.rs,api.rs}`,
   `src/testing.rs`.
3. Configure `Application::configure()` with `.with_routing(...)`, `.with_middleware(...)`,
   typed services/config; wire logging/tracing defaults and graceful shutdown.
4. Port `GET /health` as the first handler; add framework `/up` health route if it does not
   conflict with the existing monitored `/health`.
5. Configure CORS (permissive on all routes), compression layer parity, trusted proxies
   (`127.0.0.1`, `::1` behind Caddy as in reference repos, only if applicable to scraper's
   deployment), and request IDs/context through framework defaults.
6. Replace `.env` loading with framework env; verify config compatibility table.
7. Set up `src/testing.rs` with `for_testing(env!("CARGO_MANIFEST_DIR"))`, `APP_ENV=testing`,
   `CACHE_STORE=memory`, `QUEUE_CONNECTION=sync`, etc., and port one smoke test.

Exit criteria: application boots through `cargo run` on port 4091 with legacy env; `/health`
returns `{"status":"ok","version":"<pkg version>"}`; `/up` responds; CORS preflight + compressed
responses verified; framework test harness works; no old bootstrap code runs.

### Phase 3 — HTTP Surface and Feature Slices

Port the framework adapter layer first, then the features in increasing risk order.

3.0 Foundation:
- Define `support/errors.rs` (`AppError`) mapping to legacy statuses and JSON envelope, wired
  through framework error renderer; preserve logging of internal causes without leaking details.
- Define request validation pattern (`#[laravel::input]`/`#[laravel::query]` + `#[validate]`)
  with legacy 400 envelope on failure; add tests before porting handlers.
- Implement `routes/catalog.rs` metadata strategy + parity test (mounted routes vs OpenAPI vs
  dashboard catalog).

3.1 Simple feature groups (26 endpoints):
- `health` (already), `image` (2, raw bytes responses), `misc` (4), `tools` (6), `search` (5),
  `stalk` (3), plus favicon routes when dashboard lands. Port handlers into
  `src/http/handlers/<feature>/`; adapt query extraction/validation; keep domain `repository.rs`
  code with error conversions.

3.2 Scraper groups (33 endpoints):
- `anime` (11), `anime2` (11), `komik` (11). Handlers thin; keep `features/<name>/` model,
  parser, repository, use_cases, wiring. Port wire-shape tests with existing golden fixtures.

3.3 Download group (25 endpoints):
- `download/*` platform handlers, `detect_platform`, `serve_merged_file` (`/file/yt_merge/...`),
  and `scrapers/` engine. Wrap subprocess calls through `services/process.rs` using
  `laravel::process::Process` or singleton command service; make binary/script paths configurable
  with legacy fallback paths; keep `spawn_blocking`-equivalent behavior (framework task helpers)
  so request threads are not blocked. Ensure merged file response keeps `video/mp4`, inline
  disposition, traversal validation and 404 on missing file.

3.4 Dashboard public routes (4 endpoints + docs):
- `/`, `/api/status`, favicons (may land with Phase 4 telemetry if snapshot dependency).

For every endpoint: preserve exact path, method, query parameter names, optional/default
handling, success body shape (e.g. `{"status":"Ok","data":...}`, `DownloadResponse::ok`, raw JSON
for tools), status codes, `Cache-Control` headers, and error envelope. Do not batch-migrate all
features in one commit if a smaller slice can be verified independently.

Exit criteria: all 83 routes mounted through `src/routes/api.rs`/`web.rs`; route/catalog/OpenAPI
parity test green; response/error/validation tests green; `cargo run -- route:list` lists the
full surface; no request handler depends on `inventory` or raw custom bootstrap.

### Phase 4 — Dashboard, Telemetry, OpenAPI, Cache/Redis

Tasks:

1. Port `observability::telemetry` registry/snapshot to `services/telemetry.rs`; implement
   middleware that records per matched-route-template counters, status classes, latency stats,
   in-flight, last-seen/error/staleness, and excludes dashboard paths (`/`, `/api/status`,
   `/docs*`, `/favicon.*`) while keeping `/health` monitored. Preserve Redis key prefix/format
   and idempotent absolute-value flush.
2. Port `status_store` write-behind to a framework tick/task with final flush on shutdown;
   verify hydration before listener accepts traffic and graceful degradation without Redis.
3. Port homepage to `resources/views/home.html` MiniJinja view + serialized snapshot; keep poll
   script, sparkline/throughput data, all HTML markers asserted by tests, favicon declaration,
   and `Cache-Control: no-store`. Serve favicons as before.
4. Port `/api/status` snapshot JSON with the same field names/types (`service`, `stats`,
   `overall`, `counts`, `groups`, `cold_start`, `persistence`, `throughput`, `generated_at_ms`).
5. Port OpenAPI metadata and endpoints `/api-docs/openapi.json` and `/docs`; assert the
   document covers every mounted route and preserves tag/title metadata; preserve Swagger UI
   accessibility at `/docs` (redirect to static UI or served page).
6. Replace custom cache with `laravel::cache` (`remember`/`put`/`get`, TTL semantics, cache
   prefix) or a thin adapter if caller code needs the existing `CachePort` shape. Verify
   read-through behavior tests (miss computes, hit reuses, undecodable recomputes, write failure
   non-fatal, compute failure propagates). Verify Redis-unavailable path never fails a request.
7. OTel metrics: enable framework `opentelemetry` wiring; keep env var names; verify metric
   emission disabled when endpoint unset (no per-request overhead) and shutdown flush.

Exit criteria: ported `status_dashboard`, `read_through` and live `redis_backend` (ignored) tests
pass; homepage renders from view with all markers; Redis persistence survives restart and matches
existing key shape; `/docs` + OpenAPI parity green.

### Phase 5 — Background Tasks and Dead-Code Retirement

Tasks:

1. Replace `mytheclipse::cron` + in-memory queue with a framework mechanism:
   - Preferred for current behavior: `with_ticks` task in `src/app.rs` running at the same
     process cadence, firing the daily UTC 02:00 cache-cleanup trigger once per day (guarded
     against double-fire/overlap), restricted `.when(|host| host.is_server())`.
   - If Phase 0 chose `#[schedule::tasks]` + a real job/worker instead, add the deploy service
     for `schedule:work`/`queue:work` and document it; do not leave a worker-dependent task
     unstarted.
2. Keep the repair handler as the same log/no-op behavior (or clearly documented job type); do
   not invent real cache repair logic in this migration.
3. Delete dead modules after porting: `events/bus.rs`, `core/job_queue.rs`, custom shutdown/panic
   wrapper, unmounted `middleware_logging.rs`, `request_id.rs`, `middleware_ratelimit.rs`, no-op
   `bootstrap/setup.rs`, unused config sections. If a framework `Throttle` is desired later, it
   must be an explicit separate change with tests and docs.
4. Verify panic behavior/reporting under framework; verify graceful shutdown drains in-flight
   requests and flushes status store.

Exit criteria: task cadence/guard tests pass; no `mytheclipse*` dependency or imports remain;
service boots and serves with Redis down; clean shutdown flushes Redis counters.

### Phase 6 — Deployment, CI, Packaging, Documentation

Tasks:

1. Dockerfile: single-crate build (`COPY Cargo.toml Cargo.lock`, root `src`, `resources`,
   `public` as needed); runtime includes `resources/views` and `public` plus existing runtime
   libs; remove `apps/` paths; keep healthcheck `/health`, port 4091, tini/python3 needs; verify
   `ldd` and runtime smoke (homepage + `/health` + one API endpoint).
2. `scripts/deploy-direct.sh` + `.github/workflows/deploy.yml`:
   - payload artifact includes binary, `scrape_media.py`, and runtime assets (`resources/views`,
     `public/` if used); deploy installs them beside the binary/current release and passes the
     new digest/check;
   - set `APP_BASE_PATH` for the systemd unit (or WorkingDirectory + env), matching TeleUploader;
     keep rollback (previous release/binary) and `/health` gate unchanged;
   - update verify step if needed (still `/health`).
3. `release.yml`: validate tag against root `[package] version` and `package.json`; keep GHCR
   image list `.github/docker-images.json`; ensure context/file remain valid.
4. `lefthook.yml`, `package.json`, `.gitignore`, `rustfmt.toml`, `.env.example`, README: rewrite
   layout/run/env/deploy sections for single-crate Laravel Rust; document removed dead files;
   document deprecated env vars; update test/build commands.
5. `.github/workflows/*`: add a CI workflow (PR + main) with fmt, clippy `--all-targets -D
   warnings`, tests with passing-count assertion, `cargo build --release --locked`, and
   `cargo run -- route:list` smoke; keep deploy workflow able to run tests on main.
6. Remove verified-dead files (`ecosystem.config.cjs`, `scripts/migrate.sh`,
   `release-notes-writer.cjs`, `check_image_cache_db.sh`, `stalk_tiktok.py`, `graphify-out/`
   only if not user data, etc.) after grep/ops audit; keep `scrape_media.py`.

Exit criteria: CI green from a clean checkout; Docker image builds and serves `/health` and `/`;
deploy script dry-run (`SKIP_RESTART=1`/isolated dirs) passes; production env variables all map
to typed config; version bump + release tag validation work with root manifest.

### Phase 7 — Cutover and Post-Migration Cleanup

Tasks:

1. Merge the migration branch only after Phase 3–6 gates pass; deploy through the existing
   workflow and watch startup/health/logs/status dashboard.
2. Run production smoke checks: `/health`, `/`, `/api/status`, `/api-docs/openapi.json`, `/docs`,
   favicons, one endpoint per feature group, `/file/yt_merge` validation, a download endpoint
   that uses yt-dlp if available, Redis persistence across restart, graceful shutdown behavior.
3. Confirm zero remaining references to `apps/`, workspace crates, `mytheclipse`, SeaORM,
   inventory plugin framework, old deploy paths; update README/CHANGELOG if required.
4. Keep the previous deploy payload/release for rollback; after a stable window remove old
   workspace build artifacts and document the final architecture.

Exit criteria: production confirmed healthy on Laravel Rust; rollback window passed; docs match
the tree; no dead migration scaffolding left behind.

---

## 8. Endpoint Migration Checklist

Capture the canonical list in Phase 0 from `core::plugin::endpoints()` / merged OpenAPI. Track
each group's status in the PR/plan; every endpoint must have:

- [ ] route mounted in `src/routes/api.rs` or `web.rs` with the same method/path;
- [ ] handler in `src/http/handlers/<feature>/` with framework input/validation;
- [ ] legacy status code + envelope + headers verified by test (or wire fixture);
- [ ] documented in OpenAPI + shown in `/api/status` catalog (except dashboard-excluded routes);
- [ ] error paths verified: missing/invalid param → 400, unknown resource → 404, upstream
      failure → 502, internal → 500 generic message.

Groups and counts to check off: `health` 1, `dashboard` 4, `anime` 11, `anime2` 11, `komik` 11,
`download` 25, `image` 2, `misc` 4, `search` 5, `stalk` 3, `tools` 6 — total **83**.

---

## 9. Testing Strategy

Port every existing test suite to the framework test harness (`#[laravel::test]` with
`app::testing::create`, `src/testing.rs`); keep fixture files and exact assertions.

| Existing suite | Target |
| --- | --- |
| `wire_contract.rs` + `tests/fixtures/wire/*.json` | Keep unchanged; proves DTO serialization parity |
| `status_dashboard.rs` | `#[laravel::test]` HTTP request tests: HTML markers, headers, status JSON fields, route-template recording, dashboard exclusion, health monitored, favicon, OpenAPI coverage |
| `zod_requests.rs` | Framework validation tests for representative query structs + legacy 400 envelope behavior |
| `plugin_registration.rs` | Route↔catalog↔OpenAPI parity test (every mounted route documented once; no phantom docs) |
| `read_through.rs` | Cache read-through policy tests against framework cache / adapter |
| `redis_backend.rs` (ignored) | Keep ignored live-Redis suite against `laravel::redis`/`laravel::cache`; same env vars (`REDIS_URL`, `SCRAPER_TEST_REDIS_URL`, `DATABASE_URL` if needed) |
| `foster_parenting.rs` | Parser regression tests (unchanged) |
| `infra_round2.rs` | Replace mytheclipse-specific assertions with framework task/ticks/shutdown tests or delete obsolete ones with rationale |

Additional required tests:

- route inventory snapshot: 83 routes; `/api-docs/openapi.json` operation count matches;
- error mapping: 400 / 404 / 502 / 500 envelope shape and generic internal message;
- CORS preflight + permissive headers; compression (`gzip`/`br`) on responses;
- homepage view renders all snapshot markers from `resources/views/home.html`;
- config compatibility: legacy env vars produce expected typed config values (port 4091 default,
  Redis fallback names, etc.);
- external process service via `process::fake()`: yt-dlp/json parsing, Playwright fallback path
  resolution, pinterest-dl, failure mapping;
- graceful shutdown/status-store flush (tick + final flush) if feasible in framework test mode.

Gate commands (run before every merge/phase completion):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --locked --all-features
cargo build --release --locked
cargo run -- route:list
```

Also keep the live-Redis ignored test command documented and run against an isolated Redis.
Do not claim completion from compilation alone; include actual command output in the report.

---

## 10. Risks and Open Questions (resolve in Phase 0)

1. **OpenAPI/catalog without `inventory`**: framework routes are explicit; the status dashboard
   and OpenAPI must still derive from one source of truth. Decide macro/route descriptor or
   introspection + parity test; do not maintain two hand lists.
2. **Validation/error shape drift**: framework validation defaults (422 / redirects) differ
   from legacy 400 JSON envelope. Custom renderer is required; test every error path.
3. **CORS scope**: framework default CORS covers `api/*`, but scraper routes live at `/`,
   `/download`, `/tool`, `/stalk`, `/image`, etc. Must replicate permissive behavior globally.
4. **Telemetry middleware and route templates**: global middleware runs before routing in
   laravel-rust; verify where matched-route metadata is available and how unmatched/404 and
   dashboard exclusion are recorded.
5. **Redis optionality and failover**: current cache degrades silently; framework cache stores
   may return errors when Redis is down. Verify failover store (`redis` → `memory`) or adapter
   behavior preserves non-fatal requests, plus status persistence key format.
6. **Background task process model**: ticks run inside the server; schedule+jobs need extra
   `schedule:work`/`queue:work` processes. Preserve current in-process daily behavior without
   adding an unstarted worker; document if a worker process is introduced.
7. **Runtime views/base path**: `resources/views/home.html` is read at runtime; production
   deploy currently only ships binary + `scrape_media.py`. Must update deploy/systemd with
   `APP_BASE_PATH` and assets, and verify no 404/500 homepage after deploy. (Alternative:
   compile-time embed via `Html::raw(include_str!)` if deploy constraints are unacceptable;
   decide in Phase 0 and record.)
8. **External tools**: yt-dlp, pinterest-dl, python/Playwright paths are hard-coded under
   `/home/code/...`; production host may differ. Make configurable with legacy fallbacks; audit
   `sh -c` usage in `pinterest.rs` for input safety; preserve runtime image dependencies.
9. **Framework beta drift**: `laravel-rust 0.3.x` is pre-1.0; pin the version, read the crate's
   bundled docs, and re-verify signatures before each phase. Do not copy APIs from `main`.
10. **Large surface / regression risk**: 83 endpoints, many upstream-dependent. Use the wire
    fixtures + slice-by-slice ports + branch isolation; production deploy only after full suite.
11. **Unused configuration**: `JWT_SECRET`/SMTP/MINIO required/parsed today but unused; removing
    requirements is safe only after confirming nothing in ops scripts depends on their presence.
12. **Database feature**: scraper has no tables; adding `database-postgres` only because the
    template does would add config/boot surface. Prefer omitting unless framework requires it.

---

## 11. Operating Rules for Implementation Agents

1. Inspect before editing; read the pinned crate's `docs/` for every framework API you touch.
2. Work in small vertical slices; keep the branch compiling and its tests passing after each
   slice. Do not start the next feature group while the previous group's gate is red.
3. Never invent framework APIs or imports; verify against the installed crate and reference
   repos (`TeleUploader`, `GitFerrum`, `GMW`).
4. Preserve public behavior first; cleanup/refactors second.
5. Keep domain parsing/scraping logic intact unless a compile-boundary change requires a minimal
   adapter; do not "improve" scraping behavior during this migration.
6. Update this plan's checklists/notes when a phase decision is made (especially Phase 0
   decisions); keep documentation truthful.
7. Report exactly: what changed, files/modules, commands run, pass/fail results, known
   limitations, next task. No completion claims without executed evidence.

---

## 12. Definition of Done

The migration is done only when:

- one root Cargo package with `[lib] name = "app"` and binary `scraper` exists; `apps/` and
  workspace configuration are gone;
- `laravel-rust` owns application startup, routing, config, middleware, Redis/cache, logging and
  test harness; no `mytheclipse*`, `sea-orm`, `inventory`, `zod-rs` or custom plugin/bootstrap
  code remains;
- all 83 endpoints, homepage, status JSON, OpenAPI/docs, health, favicons and merged-file route
  are preserved and verified by tests + running smoke checks;
- Redis persistence and graceful degradation behavior match; daily task behavior is preserved;
- CI gates, Docker build, artifact deploy, version bump and release validation pass;
- README/docs/.env.example describe the actual Laravel Rust single-crate project;
- no known regression, hidden fallback, or unverified framework assumption remains.
