# Umbrust Deep-Review Remediation Plan

**Date**: 2026-08-29  
**Status**: Proposed  
**Scope**: Entire workspace, Web Studio, Python bridge, frontend, deployment, and documentation contracts

## 1. Release Assessment

Current worktree is not production-ready. Release remains blocked by:

1. Authentication and credential exposure.
2. Non-functional worker deployment contracts.
3. Browser/CDP execution correctness.
4. Redis task-loss and stale-claim behavior.
5. SSRF and unauthenticated telemetry.
6. Synthetic Web Studio data and incomplete API wiring.

Passing compilation and unit tests do not clear these blockers. Existing browser, Redis, and UI tests are primarily mocked or permissive and do not validate production behavior.

## 2. Execution Rules

- Preserve unrelated dirty-worktree changes.
- Implement one workstream at a time.
- Add regression tests with every behavioral fix.
- Do not seed production credentials or sample records.
- Do not mark workstream complete until its acceptance criteria and relevant integration test pass.
- Run `make gate-check` after each milestone; coverage tooling failure must be resolved or explicitly documented.
- Run `cd crates/umbrust-ui/ui && npm run build` after frontend changes.

## 3. Phase 0: Configuration and Threat Boundary

### 0.1 Remove insecure defaults

Targets:

- `crates/umbrust-ui/src/config.rs`
- `crates/umbrust-ui/src/server.rs`
- `crates/umbrust-cli/src/lib.rs`
- `docker-compose.yml`
- `deploy/docker/`
- `deploy/k8s/umbrust/`

Changes:

- Parse `UMBRUST_STUDIO_HOST`, `UMBRUST_STUDIO_PORT`, `UMBRUST_STUDIO_DATABASE_URL`, `UMBRUST_STUDIO_REDIS_URL`, and JWT secret from environment/config.
- Reject startup when production mode has missing or weak JWT secret.
- Remove hardcoded admin password and default admin seed.
- Make anonymous localhost behavior explicit and enforce it in middleware, or remove unused setting.
- Restrict CORS to configured origins.
- Add request body limits, security headers, CSP, and authentication rate limiting.
- Never log database URLs or credentials.

Acceptance:

- Fresh production startup fails closed without explicit secret/configuration.
- No credentials appear in source, frontend defaults, logs, Compose, or Helm templates.
- Auth tests cover expired tokens, invalid signatures, role changes, registration policy, and origin policy.

### 0.2 Harden JWT and RBAC

Targets:

- `crates/umbrust-ui/src/auth.rs`
- `crates/umbrust-ui/src/routes.rs`
- `crates/umbrust-ui/src/storage.rs`

Changes:

- Add issuer, audience, explicit algorithm validation, and bounded token lifetime.
- Resolve user from storage on protected requests; do not trust stale role claims.
- Normalize and validate email/password input.
- Enforce authorization centrally through route middleware.
- Add audit records for login, registration, role changes, spider mutations, execution, and DLQ actions.
- Replace startup table creation with SeaORM migrations supporting SQLite and PostgreSQL.
- Add foreign keys, indexes, uniqueness constraints, and transactional seed handling.

Acceptance:

- Revoked or demoted users lose access without waiting for token expiry.
- Schema upgrade and rollback tests pass for both supported database dialects.
- No `unwrap`, `expect`, or panic path remains in production auth/storage code.

## 4. Phase 1: Network and SSRF Safety

Targets:

- `crates/umbrust-ui/src/inspector.rs`
- `crates/umbrust-net/src/client.rs`
- `crates/umbrust-net/src/doh.rs`
- `crates/umbrust-net/src/tls.rs`

Changes:

- Validate URL scheme and hostname before server-side fetch.
- Resolve hostnames and reject loopback, private, link-local, multicast, metadata-service, and reserved addresses.
- Revalidate every redirect target.
- Enforce response byte limits, header limits, timeout budgets, and content-type policy.
- Route HTTP resolution through configured DoH or explicitly document trusted resolver behavior.
- Replace silent client-construction fallback with structured startup/fetch errors.
- Either implement claimed TLS/HTTP2 fingerprint behavior or correct architecture/docs to describe Rustls capabilities accurately.
- Bound proxy-client cache and normalize proxy keys.

Acceptance:

- SSRF tests reject IPv4/IPv6 private ranges, DNS rebinding, redirects to private addresses, unsupported schemes, and oversized responses.
- DoH integration test proves fetcher uses configured resolver path.
- Transport tests distinguish timeout, DNS, TLS, HTTP, and challenge failures.

## 5. Phase 2: Browser/CDP Correctness

Targets:

- `crates/umbrust-browser/src/pool.rs`
- `crates/umbrust-browser/src/cdp.rs`
- `crates/umbrust-browser/src/driver.rs`

Changes:

- Read `/json/version` and use returned browser websocket URL.
- Create/select a page target and use its page websocket endpoint or implement browser-level target sessions correctly.
- Fail launch when Chromium is not ready before deadline; terminate child and clean profile directory.
- Replace fire-and-forget CDP commands with request/response correlation and error propagation.
- Track request metadata from `Network.requestWillBeSent`.
- Fetch response bodies after `Network.loadingFinished` with `Network.getResponseBody`.
- Preserve actual status, headers, final URL, redirects, method, and response body.
- Make browser lease cleanup await child termination when runtime permits; avoid spawning cleanup from invalid runtime contexts.
- Replace modulo CDP ports with OS-assigned or collision-checked ports.

Acceptance:

- Real Chromium integration test navigates, evaluates JavaScript, clicks, follows redirect, captures JSON/XHR body, and reports failures.
- Launch timeout returns an error and leaves no child/profile residue.
- Browser status and final URL match actual network behavior.

## 6. Phase 3: Redis Queue Durability

Targets:

- `crates/umbrust-cluster/src/redis_queue.rs`
- `crates/umbrust-cluster/src/worker.rs`
- `crates/umbrust-cli/src/lib.rs`
- `deploy/docker/Dockerfile.worker`
- `deploy/k8s/umbrust/templates/worker-deployment.yaml`

Changes:

- Define one canonical CLI contract: Redis URL, stream, group, consumer, DLQ, retry policy.
- Update Docker and Helm manifests to use that contract; remove unsupported flags.
- Ensure worker starts metrics endpoint only when implemented, otherwise remove probes/ports.
- Preserve original payload/spec in every DLQ record.
- Add retry count and failure reason fields.
- Implement bounded exponential backoff with jitter and terminal DLQ routing.
- Process results returned by stale-task reclaim; never discard claimed IDs.
- Use unique stable consumer IDs per worker instance.
- Make acknowledgement policy explicit and safe by default: successful processing only.
- Add DLQ list, replay, and purge API/CLI only after queue semantics exist.

Acceptance:

- Redis integration test covers success, transient failure, retry exhaustion, DLQ replay, malformed payload, worker crash, and stale claim recovery.
- No task disappears without success acknowledgement or complete DLQ record.
- Helm template renders only supported binary arguments.
- Docker worker starts against Compose Redis with a real health check.

## 7. Phase 4: Spider Reliability and Data Integrity

Targets:

- `crates/umbrust-spider/src/templates.rs`
- `crates/umbrust-spider/src/checkpoint.rs`
- `crates/umbrust-spider/src/robots.rs`
- `crates/umbrust-spider/src/link_extractor.rs`
- `crates/umbrust-spider/src/export.rs`
- `crates/umbrust-spider/src/session.rs`

Changes:

- Replace unbounded result and work channels with bounded backpressure.
- Validate concurrency and crawl limits at configuration boundaries.
- Persist discovered pending URLs before checkpoint acknowledgement.
- Propagate checkpoint save errors and implement crash-safe atomic replacement with durability policy.
- Honor `follow`, session, robots, and crawl-delay configuration in engine execution.
- Apply robots rules by user-agent group and choose explicit fail-open/fail-closed policy.
- Escape XML names/values and validate export schema.
- Add URL canonicalization and domain normalization.

Acceptance:

- Crash/resume test preserves pending work and avoids duplicate completion.
- Crawl-rule tests prove follow=false, robots denial, delay, domain boundaries, and session propagation.
- Export tests reject or safely encode hostile XML names/content.

## 8. Phase 5: DOM and Python Contract Safety

Targets:

- `crates/umbrust-dom/src/simd.rs`
- `crates/umbrust-dom/src/selector.rs`
- `crates/umbrust-dom/src/adaptive.rs`
- `crates/umbrust-dom/src/markdown.rs`
- `crates/umbrust-py/src/lib.rs`
- `crates/umbrust-py/python/umbrust/`

Changes:

- Return structured length-mismatch errors from SIMD API.
- Remove production panic paths and silent regex initialization failures.
- Define XPath support honestly; reject unsupported expressions instead of reinterpretation.
- Validate adaptive relocation candidates with complete fingerprint scoring and schema checks.
- Bound markdown/document input sizes.
- Reject zero batch concurrency and return per-URL errors without aborting unrelated results.
- Avoid nested Tokio runtime ownership hazards in PyO3 usage.
- Remove tracked compiled extension and `node_modules`; build artifacts in packaging/CI only.

Acceptance:

- Property tests cover malformed HTML, selector escaping, SIMD length mismatch, mutation relocation, and oversized input.
- Python tests cover empty batch, zero concurrency, partial failure, cancellation, and repeated engine lifecycle.
- Package install builds extension from source/wheel pipeline without tracked binaries.

## 9. Phase 6: Web Studio Truthfulness

Targets:

- `crates/umbrust-ui/src/routes.rs`
- `crates/umbrust-ui/src/telemetry.rs`
- `crates/umbrust-ui/ui/src/api/`
- `crates/umbrust-ui/ui/src/hooks/`
- `crates/umbrust-ui/ui/src/components/`

Changes:

- Define versioned API schemas and generate or centrally share TypeScript/Rust contracts.
- Replace fabricated cluster metrics with worker/Redis/proxy telemetry.
- Authenticate websocket handshake without query-string bearer tokens; enforce role access.
- Connect `TelemetryHub` to real metrics/events producers.
- Implement spider start as actual queue dispatch, not run-record insertion only.
- Implement DLQ, jobs, pause/resume, export, and RBAC actions through backend APIs.
- Remove localStorage role fabrication; call `/auth/me` and handle expiry.
- Synchronize flow graph and YAML through one typed model.
- Add loading, error, empty, and permission states.

Acceptance:

- Browser E2E test logs in, loads real overview data, creates/starts a spider, receives telemetry, and displays backend errors.
- Websocket rejects missing/invalid tokens and unauthorized roles.
- No hardcoded QPS, proxy counts, jobs, DLQ tasks, admin identity, or success-on-catch behavior remains.

## 10. Phase 7: Verification and Release Gate

Required commands:

```bash
make gate-check
cd crates/umbrust-ui/ui && npm run build
docker compose config --quiet
helm lint deploy/k8s/umbrust
```

Additional required environments:

- Real Chromium.
- Real Redis 7.
- SQLite and PostgreSQL.
- Network-isolated SSRF test harness.

Release criteria:

- All critical/high findings closed or formally accepted with owner and expiry.
- `make gate-check` passes, including coverage threshold.
- Coverage tool executes all generated test binaries reliably.
- No tracked build artifacts, secrets, local machine artifacts, or dependency directories.
- Deployment manifests match supported CLI/runtime contracts.
- Production smoke test passes against Compose and Kubernetes-like configuration.

## 11. Suggested Ownership Order

1. Platform/security: Phase 0 and Phase 1.
2. Runtime/cluster: Phase 2 and Phase 3.
3. Spider/data: Phase 4 and Phase 5.
4. Web Studio: Phase 6.
5. Release engineering: Phase 7.
