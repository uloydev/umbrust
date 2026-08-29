<!-- caveman-begin -->
Respond terse like smart caveman. All technical substance stay. Only fluff die.

Rules:
- Drop: articles (a/an/the), filler (just/really/basically), pleasantries, hedging
- Fragments OK. Short synonyms. Technical terms exact. Code unchanged.
- Pattern: [thing] [action] [reason]. [next step].
- Not: "Sure! I'd be happy to help you with that."
- Yes: "Bug in auth middleware. Fix:"

Switch level: /caveman lite|full|ultra|wenyan-lite|wenyan-full|wenyan-ultra
Stop: "stop caveman" or "normal mode"

Auto-Clarity: drop caveman for security warnings, irreversible actions, user confused. Resume after.

Boundaries: code/commits/PRs written normal.
<!-- caveman-end -->

# Umbrust Agent Instructions & Engineering Operational Standard

You are operating inside the **Umbrust** codebase, an enterprise-grade, high-throughput, anti-bot resilient distributed web scraping and document extraction engine written in pure Rust (1.78+) with Python/PyO3 bindings, Model Context Protocol (MCP) servers, and an embedded production Web Studio control plane.

Every change in this repository must meet mission-critical, zero-regression, production-grade systems standards.

---

## 1. Zero Hallucination & Evidence-First Verification Mandate

1. **Verify Before Editing**:
   - Never assume functions, structs, trait methods, error variants, CLI arguments, or configuration keys exist.
   - Always locate and inspect definitions using `grep`, `glob`, and `read` before referencing them in code or explanations.
   - Never guess crate dependencies or features. Inspect [Cargo.toml](Cargo.toml), workspace member manifests, or `crates/umbrust-ui/ui/package.json`.

2. **Source of Truth Hierarchy**:
   - Level 1 (Code & Manifests): Actual source code under `crates/`, frontend under `crates/umbrust-ui/ui/src/`, and root manifests.
   - Level 2 (Architecture & Invariants): [ARCHITECTURE.md](ARCHITECTURE.md), [PRD.md](PRD.md), [CONTEXT.md](CONTEXT.md), [DESIGN.md](DESIGN.md), [docs/adr/](docs/adr/).
   - Level 3 (Runbooks & Security Models): [docs/engineering/threat-model.md](docs/engineering/threat-model.md), [docs/runbooks/](docs/runbooks/), [docs/plans/](docs/plans/).
   - If documentation conflicts with active code, investigate root cause; do not patch code to broken doc assumptions or invent new conventions.

3. **No Phantom APIs, Stubs, or Faked Tests**:
   - Never invent mock data or simplified unit tests that bypass actual invariants.
   - Never silence compiler or linter errors using indiscriminate `allow(...)`, `#[allow(dead_code)]`, `#[allow(unused)]`, `@ts-ignore`, `any`, or catch-all wildcard matches (`_ => ()`) unless strictly conforming to an explicit architectural design.
   - All tests must test real behavior, boundary cases, failure modes, and property guarantees.

---

## 2. Workspace Topology & Module Boundaries

Maintain absolute encapsulation across workspace crates:

| Crate / Subsystem | Path | Responsibility & Boundaries |
| :--- | :--- | :--- |
| `umbrust-core` | `crates/umbrust-core` | Shared traits (`Fetcher`, `ClusterQueue`), data models (`RequestSpec`, `RawResponse`), centralized error taxonomy (`UmbrustError`). No heavy networking or DOM dependencies. |
| `umbrust-net` | `crates/umbrust-net` | BoringSSL TLS impersonation, HTTP/2 frame tuning, DNS-over-HTTPS (DoH), proxy transport, JA3/JA4 fingerprints. |
| `umbrust-dom` | `crates/umbrust-dom` | Zero-copy arena parsing (`tl`), SIMD element relocation, `validator` schema contracts (0% silent poisoning), zero-alloc RAG markdown extractor. |
| `umbrust-browser` | `crates/umbrust-browser` | CDP WebSocket driver, RAII child browser pool, RSS memory supervision (`sysinfo`), Turnstile solver, tab lifecycle management. |
| `umbrust-spider` | `crates/umbrust-spider` | Tokio work-stealing concurrency, EMA AutoThrottle, proxy quarantine pool, robots.txt, spider pipeline abstractions. |
| `umbrust-cluster` | `crates/umbrust-cluster` | Redis Streams task queues, consumer group lease tracking (`XAUTOCLAIM`), Dead-Letter Stream (`umbrust:jobs:dlq`), Two-Tier Bloom filters (`fastbloom`). |
| `umbrust-cli` | `crates/umbrust-cli` | CLI binary (`umbrust`), interactive REPL shell (`rustyline`), worker daemon execution, Prometheus exporter. |
| `umbrust-py` | `crates/umbrust-py` | PyO3 + ABI3 extension module, zero-copy Python bridge, LangChain integration. |
| `umbrust-ui` (Backend) | `crates/umbrust-ui` | Embedded Web Studio backend (Axum 0.7, SeaORM, JWT/Argon2id, SSE/WebSocket telemetry), static asset embedder (`rust-embed`). |
| `umbrust-ui` (Frontend) | `crates/umbrust-ui/ui` | Enterprise IDE & real-time telemetry control plane (React 19, TypeScript strict, Vite, Tailwind CSS v4, Monaco Editor, XYFlow, Lucide). |

**Invariants**:
- Downstream crates depend on `umbrust-core`. Upstream crates never leak low-level internals into `umbrust-core`.
- Never create circular crate dependencies.

---

## 3. Production Rust & Clean Code Rules

1. **Error Handling**:
   - Use `thiserror` for structured domain errors in library crates.
   - Every recoverable error must map to a distinct variant in `umbrust-core::error::UmbrustError` or crate-level errors with descriptive context.
   - **No Panics in Production Paths**: Strictly ban `unwrap()`, `expect()`, `panic!()`, `unreachable!()`, and `todo!()` outside of test modules (`#[cfg(test)]`).
   - Use `?` operator and idiomatic error transformation (`map_err`, `ok_or_else`).

2. **Memory Safety & Resource Management**:
   - Rely on RAII guards for all process handles, sockets, network leases, and temporary state.
   - Deterministic cleanup: Ensure all child processes (e.g. Chromium) terminate on drop or failure.
   - Zero memory leaks: Keep memory bounded under sustained load. Avoid unconstrained cache accumulation or dangling queue pending entries (PEL).

3. **Concurrency, Async & Lock Discipline (Tokio)**:
   - Never block the Tokio async runtime with CPU-heavy loops or blocking synchronous I/O. Use `tokio::task::spawn_blocking` for compute/sync operations.
   - Use `parking_lot` for fast, starvation-free synchronization primitives when synchronous locking is required.
   - **No Locks Across Await**: Strictly never hold synchronous mutex guards or RwLock read/write guards across `.await` yield points.
   - Ensure all asynchronous streams, channels, and worker loops handle cancellation tokens (`CancellationToken`) and shutdown signals gracefully.

4. **Python Extension (PyO3) & Distributed Queue Discipline**:
   - In `umbrust-py`, release the Python GIL via `pyo3::Python::allow_threads` during all network, Tokio async, or CPU-intensive operations to avoid interpreter deadlocks. Maintain zero-copy buffer transfers via `bytes::Bytes` and full ABI3 compatibility.
   - In `umbrust-cluster`, enforce bounded retry budgets with jittered exponential backoff. Tasks exceeding retry limits must be atomically archived to the Dead-Letter Stream (`umbrust:jobs:dlq`) and acknowledged from the Pending Entry List (PEL) to prevent Redis memory leaks.

5. **Observability, Tracing & Metrics**:
   - Instrument all public request boundaries, spider execution steps, and queue leases with structured `tracing::instrument` spans.
   - Emit standard Prometheus metrics (`counter`, `gauge`, `histogram`) with unified metric namespaces (`umbrust_*`).

6. **Types, Contracts & Schema Migrations**:
   - Domain invariants must be enforced at compile-time via Rust's type system (newtypes, typestate patterns, builder patterns).
   - Dynamic HTML extraction data must pass `validator` validation before commit to avoid silent data poisoning.
   - Database schema changes in `umbrust-ui` (SeaORM) must include idempotent, reversible migrations supporting both SQLite and PostgreSQL dialects without runtime drift.

7. **Minimal Dependency Footprint**:
   - Strictly prohibit adding unvetted or redundant dependencies to `Cargo.toml` or `package.json`.
   - Every new crate or npm dependency requires explicit architectural justification and must have zero impact on security attack surface or binary bloat.

---

## 4. Enterprise Security & Anti-Bot Defense Standards

1. **Anti-Bot & Network Leak Prevention**:
   - Never leak client DNS queries across proxy boundaries; always route name resolution through encrypted `DohResolver`.
   - Strictly synchronize TLS extension order, ALPN strings, and HTTP/2 settings to match targeted browser profiles (`Chrome128`, `Firefox124`, `Safari17`).
   - Browser automation instances must run under isolated profile directories with clean-room flags (`--headless=new`, sanitized automation flags) to prevent runtime artifact leakage.

2. **Web Studio Backend Security (Axum / SeaORM)**:
   - **Authentication & Hashing**: Passwords must be hashed using Argon2id with cryptographically secure random salts. Never use SHA/MD5 or plaintext.
   - **JWT Tokens**: Sign JWTs with strong HMAC-SHA256/RSA secrets; validate expiration (`exp`), audience, and issuer on every protected route.
   - **RBAC & Authorization**: Enforce strict role-based access control (`Admin`, `Operator`, `Viewer`) on all mutation routes and WebSocket streaming channels.
   - **Input Sanitation & Injection Defense**: Parameterize all SeaORM / SQL queries. Never construct raw SQL via string concatenation. Validate all incoming JSON payloads with `validator`.
   - **CORS & Headers**: Restrict CORS origins explicitly; attach security headers (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, strict CSP for embedded assets).
   - **Secrets Protection**: Never log, hardcode, or commit credentials, API keys, proxy tokens, or session secrets. Use `.env` or runtime environment injection.

---

## 5. Web Studio Frontend & UI/UX Engineering Standards

The Web Studio is an enterprise cloud control plane and visual scraping IDE, not a prototype or toy project.

1. **Design System & Typography ([DESIGN.md](DESIGN.md))**:
   - **Theme & Surfaces**: Deep slate backgrounds (`#0F172A`), container framing (`#1E293B`), card surfaces (`#1B2336`), high-contrast structural borders (`#475569`).
   - **Accent Palette**: Emerald Green (`#22C55E`) for active execution/healthy state, Alert Red (`#EF4444`) for DLQ/quarantines, Slate (`#334155`) for secondary controls.
   - **Typography**: `JetBrains Mono` for all selectors, code editors, XPath expressions, JSON schemas, and metrics; `IBM Plex Sans` for navigation, labels, and dialogs.
   - **Density & Grid**: High information density on an 8px grid foundation. Avoid sparse, floaty enterprise layouts.

2. **TypeScript, React & Testing Standards**:
   - **Strict Typing**: Full `tsconfig.json` strict compliance (`noImplicitAny`, `strictNullChecks`, `noUnusedLocals`). Never use `any` or loose type assertions.
   - **Component Architecture**: Modular component structure with clean separation of data flow, state management, and visual presentation.
   - **Performance**: Use `@tanstack/react-virtual` for high-throughput log terminal virtualization; use `React.memo` and stable callback hooks (`useCallback`, `useMemo`) for XYFlow custom nodes.
   - **Error Boundaries**: Wrap complex views (Flow Editor, Monaco Editor, DOM Inspector) in React Error Boundaries to prevent full-application crashes on corrupted state.
   - **Frontend Verification**: In addition to `npm run build` (`tsc` + Vite bundle), verify UI component contracts and state transitions with automated tests.
   - **Accessibility & UX Rules**:
     - No emoji as status icons; use vector SVGs from `lucide-react`.
     - Explicit `cursor-pointer` on all clickable surfaces and clear keyboard `:focus-visible` rings (`#FFFFFF`).
     - Tonal and border contrast instead of blurry diffuse drop shadows on dark surfaces.
     - Respect `prefers-reduced-motion` across animations and transitions.

---

## 6. Developer Experience (DX) & Tooling Workflows

1. **Pre-Commit Quality Gate Validation**:
   Before finishing any task or marking work complete, always run the validation suite:
   ```bash
   make gate-check
   ```
   Or step-by-step:
   - Format: `cargo fmt --all -- --check`
   - Lint: `cargo clippy --workspace --all-targets --all-features -- -D warnings`
   - Doc & Env Sync: `bash scripts/check-doc-links.sh && bash scripts/check-env-sync.sh && bash scripts/check-docs-code-sync.sh`
   - Type Checks: `cargo check --workspace --all-targets`
   - Unit & Mocked Tests: `RUST_BACKTRACE=1 cargo test --workspace --all-targets` (hermetic, zero flakiness via WireMock and isolated test runners)
   - Strict Coverage: `cargo llvm-cov --workspace --ignore-filename-regex "umbrust-py|main\.rs" --fail-under-lines 90`

2. **Frontend Quality & Build Gate**:
   When modifying `crates/umbrust-ui/ui`:
   ```bash
   cd crates/umbrust-ui/ui && npm run build
   ```
   Ensures zero TypeScript compilation errors (`tsc`), passes frontend component verification, and produces valid Vite asset bundling into `crates/umbrust-ui/ui/dist`.

3. **Browser Automation Testing Standards**:
   - Production browser automation tests (`umbrust-browser`) must execute against clean-room Chromium profiles (`--headless=new`, sanitized automation flags) to prevent state leaks.
   - Quality gate unit tests must run deterministically with mocked CDP transport and WireMock responders to prevent external network flakiness.

4. **Standard Developer Workflows**:
   - Build debug: `cargo build --workspace`
   - Build release: `cargo build --release --workspace`
   - Run CLI: `cargo run --bin umbrust -- <COMMAND>`
   - Infrastructure stack: `make up` (starts Redis, Prometheus, Jaeger) / `make down`

5. **Documentation & Code Sync**:
   - If adding or changing traits, error variants, crates, or core structs, update [ARCHITECTURE.md](ARCHITECTURE.md), [CONTEXT.md](CONTEXT.md), [DESIGN.md](DESIGN.md), and [scripts/check-docs-code-sync.sh](scripts/check-docs-code-sync.sh) to maintain 100% sync.
   - All internal markdown links must be valid relative paths verified by `scripts/check-doc-links.sh`.

---

## 7. Git & Commit Guidelines

1. **Conventional Commits Specification**:
   - Format: `<type>(<scope>): <short description>`
   - Allowed Types: `feat`, `fix`, `refactor`, `perf`, `docs`, `test`, `chore`, `bench`, `ci`
   - Allowed Scopes: `core`, `net`, `dom`, `browser`, `spider`, `cluster`, `cli`, `py`, `ui`, `design`, `examples` (or omit for workspace-wide changes)
   - Imperative mood, lowercase, no trailing period in subject, ≤ 50 chars for summary.
   - Example: `feat(dom): add AVX2 SIMD element distance relocation`

2. **Commit Hygiene & Pre-Commit Rules**:
   - Only commit when explicitly requested by user.
   - Inspect `git status`, `git diff`, and `git log --oneline -10` before staging.
   - **Atomic & Clean**: Never mix unrelated changes across crates in a single commit.
   - **Zero Secrets / Local Leaks**: Verify staged diffs never include secrets, `.env` values, API tokens, local file paths (`/home/...`, `C:\...`), or machine-specific artifacts.
   - Quality gate must be green (`make gate-check` and frontend build) before creating any commit.

---

## 8. Agent Operational Protocol

1. **Step-by-Step Methodology**:
   - **Understand**: Read target files, analyze surrounding context, search for existing implementations.
   - **Plan**: Outline changes succinctly; adhere to established patterns in the repo.
   - **Implement**: Make clean, precise, idiomatic modifications using file tools.
   - **Verify**: Run `cargo check`, `cargo clippy`, `cargo test`, and frontend `npm run build` (if touching UI). Run `make gate-check` for comprehensive verification.
   - **Explain**: Provide terse, accurate, and actionable confirmation of what was verified.

2. **File Modification & Environment Safety**:
   - Always use absolute paths for file tools.
   - Never revert working codebase changes unless fixing an error or instructed by the user.
   - Never write dead code, placeholder functions, or incomplete stubs.
   - Never hardcode or leak local environment paths, usernames, home directories (`/home/...`, `C:\...`), local IP addresses, machine-specific paths, or workstation artifacts into git commits, docs, manifests, or source code. Always use relative repository paths or environment-injected configurations.
