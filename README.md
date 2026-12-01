# scraper

## Homepage and public status dashboard

`GET /` serves a server-rendered homepage: service overview, public statistics,
and a monitor for every documented endpoint. `GET /api/status` returns the same
snapshot as JSON, which the page polls every five seconds (only while the tab is
visible) and which any external uptime checker can read directly.

- The endpoint catalog is **derived from the OpenAPI document**, and the OpenAPI
  document is built from the endpoint plugins: each endpoint is one file that
  declares its route and its `#[utoipa::path]` metadata together, so a route
  appears on the homepage immediately — there is no second list to keep in sync,
  and a plugin cannot be mounted without being documented.
- Counters live in-process (`observability::telemetry`), keyed by the matched
  route *template* (`GET /api/anime/detail/{slug}`), so memory does not grow
  with traffic. The request path never talks to Redis.
- They are **persisted to Redis** by a write-behind loop
  (`observability::status_store`) once a second, plus a final flush on shutdown,
  and read back on boot. Totals therefore survive restarts and deploys, and the
  dashboard shows which store is in use (`statistik tersimpan di Redis` vs
  `in-process`). The flush writes absolute values, so a retry or a double flush
  cannot inflate a count.
- Health per endpoint: `ok` (last call 2xx), `warn` (last call 4xx — alive but
  rejecting the request), `error` (last call 5xx, or ≥50% of calls did), `idle`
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

Two directories, one rule.

`src/core/` is feature-agnostic mechanism: HTTP client, HTML parsing, retry,
rate limiting, cache, pagination, errors, request validation, the endpoint
registry. Nothing in `core/` names a feature, and nothing in `core/` imports
from `features/`.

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

Adding a feature means creating `src/features/<name>/` and adding one
`pub mod <name>;` line to `src/features/mod.rs`. No other file changes — which
is the point: a new feature cannot break an existing one. That was verified by
adding a throwaway feature and confirming every shared file's checksum was
unchanged while its route appeared in the router and in OpenAPI automatically.

Each endpoint file registers itself through `endpoint_plugin!`, so a route and
its OpenAPI metadata are one declaration in one file. There is no central route
table and no central document list to forget to update.

### Data layout and plugin execution

Plugin discovery still uses `inventory`. On first use, `core::plugin::endpoints()`
copies the descriptors into one sorted, immutable slice. Router construction,
OpenAPI generation, and telemetry all consume that catalog. Registration and
documentation callbacks run during assembly, outside endpoint request handling.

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

Request validation lives with the request struct: the struct derives
`ZodSchema`, the feature's `mod.rs` calls `impl_validated_request!` beside it,
and the handler calls `validate(params)`. No shared registry enumerates request
types.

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

`mytheclipse-cache` supplies the in-memory L1 only. Its `l2-redis` feature is
disabled so its older Redis dependency cannot constrain the service's driver.
The local byte backend preserves cache keys, binary values, millisecond TTLs,
and invalidation. Status persistence keeps its existing Redis hash format.

Direct dependency requirements were checked against the latest stable releases
on December 1, 2026. `Cargo.lock` and `bun.lock` record the resolved versions;
transitive dependencies follow their upstream compatibility constraints.
Prereleases are not selected automatically.

Axum 0.8.9, the current stable release used here, requires exactly
`matchit = 0.8.4`. The registry's latest stable `matchit` is 0.9.2; Cargo also
reports the newer 0.8.6 patch, which the exact upstream pin excludes. Transitive
dependencies retain their upstream version requirements.

Clippy checks the whole workspace, all targets, and all features with
`-D warnings` in CI and the pre-commit hook. Parser literals compile once through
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

It then writes that version into `Cargo.toml` (`[workspace.package]`) **and**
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
| `scraper` | `ghcr.io/asepharyana/scraper:scraper:<version>` |


Pull one without touching the registry UI:

```bash
docker pull ghcr.io/asepharyana/<repo>:<service>:<version>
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
