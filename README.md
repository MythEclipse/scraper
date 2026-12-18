# scraper

**Live:** <https://scraper.asepharyana.my.id> · API docs: <https://scraper.asepharyana.my.id/docs>

## Homepage and public status dashboard

`GET /` serves a server-rendered homepage: service overview, public statistics,
and a monitor for every documented endpoint. `GET /api/status` returns the same
snapshot as JSON, which the page polls every five seconds (only while the tab is
visible) and which any external uptime checker can read directly.

- The application is a single-crate **Laravel for Rust** app (`src/app.rs`,
  `src/routes/api.rs`) started from the official `laravel new example-app --rust`
  starter. The endpoint catalog (`src/routes/catalog.rs`) and the OpenAPI
  document are kept in parity by a test, so a route cannot be mounted without
  being documented or catalogued.
- Counters live in-process (`observability::telemetry`), keyed by the matched
  route *template* (`GET /api/anime/detail/{slug}`), so memory does not grow
  with traffic. The request path never talks to Redis.
- They are **persisted to Redis** by a Laravel `with_ticks` task
  (`observability::status_store::flush_tick`) once a second, plus a final flush
  on shutdown, and read back on boot. Totals therefore survive restarts and
  deploys, and the dashboard shows which store is in use (`persisted in Redis`
  vs `in-process`). The flush writes absolute values, so a retry or a double
  flush cannot inflate a count.
- Health per endpoint: `ok` (last call 2xx), `warn` (last call 4xx — alive but
  rejecting the request), `error` (last call 5xx), `idle`
  (never called), `stale` (last observation older than the staleness window, so
  no live verdict is asserted).
- Staleness matters because the counters outlive the process: an endpoint that
  failed days ago and has not been called since must not page anyone forever.
  Default window is 1 hour, override with `STATUS_STALE_AFTER_SECS`.
- The dashboard's own routes (`/`, `/api/status`, `/docs*`, `/favicon.*`) are
  excluded from the counters, so polling cannot drown out real traffic.
- `GET /health` stays a monitored public endpoint.
- Redis is optional. If it is unreachable the service still boots, the dashboard
  falls back to in-process numbers, and the flush warns once instead of every
  tick. Drop the stored history with
  `redis-cli --scan --pattern 'scraper:status:*' | xargs redis-cli DEL`.

## Layout

Single crate at the repository root (`[package] name = "scraper"`,
`[lib] name = "app"`), Laravel for Rust (`laravel-rust 0.4`).

`src/core/` is feature-agnostic mechanism: HTTP client, HTML parsing, retry,
cache, pagination, errors, request validation. Nothing in `core/` names a
feature, and nothing in `core/` imports from `features/`.

`src/features/<name>/` is one folder per feature. A folder owns everything about
that feature:

```
features/anime/
  mod.rs            module list + the request schemas this feature owns
  model.rs          the wire shapes it serialises
  use_cases.rs      orchestration and caching policy
  repository.rs     the scraper (URL construction + fetch)
  parser.rs         HTML -> model
  wiring.rs         the one function endpoints call
  <endpoint>.rs     one file per route: handler, request type, validation,
                    `#[utoipa::path]`, and its own registration
```

Adding a feature means creating `src/features/<name>/`, adding one
`pub mod <name>;` line to `src/features/mod.rs`, mounting its routes in
`src/routes/api.rs`, and listing them in `src/routes/catalog.rs` (the parity
test enforces the three stay in sync).

### Data layout and route metadata

`src/routes/catalog.rs` is the immutable endpoint catalog consumed by telemetry
and the dashboard; `src/routes/api.rs` mounts exactly the same routes through the
Laravel router.

Telemetry separates cold route metadata from mutable counters in two fixed,
index-aligned arrays. A registered endpoint borrows its counter by method and
route template; it does not allocate a key string, lock a map, or clone an `Arc`
to record that request. Counter fields used together remain together. Unmatched
requests, unsupported methods, and history from removed endpoints use a separate
sparse map, preserving existing status reporting and Redis keys. An unused
preallocated counter stays absent from telemetry snapshots until a request or
hydration activates it.

Shared HTTP clients are stored directly in process-wide `LazyLock` values.
Platform detection borrows the URL's host and compares domain suffixes without
building lowercase or formatted strings. These are allocation and ownership
changes; no throughput or latency improvement is claimed without a benchmark.

Request validation lives with the request struct: the struct is marked
`#[laravel::query]` (for Laravel's `Query<T>` extractor) and the feature's
`mod.rs` calls `impl_validated_request!` with its length rules beside it; the
handler calls `validate(params)` to keep the legacy 400 envelope. No shared
registry enumerates request types.

Two things are shared on purpose, both in `core/`: `pagination.rs` (the page
envelope every paged listing returns) and `anime_card.rs` (the listing card
shapes that both anime sources emit). A feature needing a different shape
declares its own type rather than editing these.

## Redis and dependency updates

Redis uses the native `redis` crate's multiplexed `ConnectionManager`. Cache
operations and dashboard persistence share it; there is no external connection
pool. Initialization and command responses have three-second timeouts. Failed
initialization remains retryable, and an initialized manager reconnects after
I/O failures. Redis stays optional: cache misses and write failures do not make
read-through requests fail, and the dashboard can use in-process counters.

The in-memory L1 (bounded, capped TTL) and byte backend are local to
`core::redis_cache` / `core::redis_backend` and preserve cache keys, binary
values, millisecond TTLs, and invalidation. Status persistence keeps its
existing Redis hash format.

`Cargo.lock` records the resolved versions; transitive dependencies follow
their upstream compatibility constraints. Prereleases are not selected
automatically.

Clippy checks all targets and all features with `-D warnings` in CI and the
pre-commit hook. Parser literals compile once through
a fallible cache; tests validate every registered regex and CSS selector.

Live Redis tests are separate from the default suite. Point both variables at
the same isolated test server, then run:

```bash
DATABASE_URL=postgres://test:test@127.0.0.1/test JWT_SECRET=redis-test-only \
  REDIS_URL=redis://127.0.0.1:6379 SCRAPER_TEST_REDIS_URL=redis://127.0.0.1:6379 \
  cargo test -p scraper-service --test redis_backend -- --ignored --test-threads=1
```

## Releases and container images

The version is decided **on your machine, before the push**, by a git hook — not
by CI. This is the same mechanism `9router` uses, and it exists because deciding
the version in CI meant pushing two interdependent refs (a bump commit and a
tag). When the tag was attempted first the server rejected it with
`missing necessary objects` and the release was lost; that happened on three
consecutive releases here.

### How it works

`lefthook` (installed by `npm run prepare`) runs `scripts/bump-version.mjs` on
pre-push. The script reads the commits you are about to push and picks a bump:

| Push range contains | Bump |
|---|---|
| any `feat(...)` / `feat:` commit | major |
| 5 or more changed files | minor |
| anything else | patch |

It then writes that version into `Cargo.toml` (`[package]`) **and**
`package.json`, regenerates `Cargo.lock` (CI builds with `--locked`, so a stale
lock is a failed build), and commits all three as
`chore: adjust package.json version (bump)`.

The hook then **stops the push once, on purpose**. The bump commit was created
during the push, so the in-flight ref cannot contain it — pushing anyway would
publish the *old* version. Push again and the bump commit goes with it.

```bash
git push            # hook bumps, commits, and stops
git push            # ships the code plus the bump commit
```

Re-running the script on an already-bumped range is a no-op, so a third push
does not bump twice. Bumping with nothing pending is also a no-op.

### Tagging a release

Pushing commits does not publish anything. A release is a tag:

```bash
git tag v1.4.0
git push origin v1.4.0
```

The tag must match both manifests, and CI enforces that — a tag that disagrees
with `Cargo.toml` or `package.json` fails the `Validate release tag` job instead
of publishing an image whose `/health` reports a different version. The tag also
has to be pushed by you: a tag pushed with `GITHUB_TOKEN` does not trigger
workflows at all, which is the whole reason the old design had to do everything
in one run.

That tag then builds and pushes one container image per service to GHCR at
exactly that version, so an image tag always matches a git tag:

This repo publishes 1 image(s):

| Package | Image |
|---|---|
| `scraper` | `ghcr.io/mytheclipse/scraper:<version>` |


Pull one without touching the registry UI:

```bash
docker pull ghcr.io/mytheclipse/<service>:<version>
```

### Adding or removing an image

Do not edit `.github/workflows/release.yml` to change which images are built.
The list lives in `.github/docker-images.json`:

```json
{ "images": [
  { "package": "<service>", "context": ".", "file": "Dockerfile" }
] }
```

- `package` becomes the GHCR path component, so it must be lowercase
  `[a-z0-9._-]`. It does not have to match the repo name.
- `context` is the build context directory, `file` the Dockerfile within it.
- `build_args` is an object of `KEY=value` pairs; the pipeline flattens it before
  the matrix, so both the object and a pre-joined `"A=1\nB=2"` string work.
- `"enabled": false` keeps an entry documented but skips building it. **An empty
  or fully disabled list fails the run** rather than publishing nothing.

Every enabled entry must have a `Dockerfile` **and** a `.dockerignore` in its
context, and both must be tracked by git — CI cannot see an untracked file, and a
missing `.dockerignore` silently ships `node_modules/` and `.git` inside the image.

`latest` tracks the newest stable release. Prereleases (`1.2.0-rc.1`) are
tagged but never promote `latest`.

### If a release fails

Check the run:

```bash
gh run list --workflow=release.yml --limit 5
gh run view <run-id> --log-failed
```

If the tag and the manifests disagree, bump, commit, push, and re-tag:

```bash
node scripts/bump-version.mjs   # or: npm run bump
git push
git tag -f v1.4.0 && git push -f origin v1.4.0
```

`git push` on its own never publishes an image: no tag, no release. That is
intentional, and it is why a normal commit push shows no release run at all.
