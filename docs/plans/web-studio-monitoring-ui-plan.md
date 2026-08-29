# Umbrust Web Studio & Monitoring UI Execution Plan

**Author**: Umbrust Core Systems Architecture Team  
**Status**: Ready for Execution  
**Target Milestone**: Umbrust Control Plane & Web Studio Release (v0.2.0)  
**Related ADR**: [ADR-0005](../../docs/adr/ADR-0005-embedded-web-studio-rbac-sqlx.md)

---

## 1. Plan Overview & Key Deliverables

This master plan provides an actionable, test-driven roadmap to build and integrate **`crates/umbrust-ui`** — an embedded Web Studio, enterprise real-time observability control plane, and visual scraping flow builder.

### Production-Grade Enterprise UX Design Standard (Tier-1 Developer Cloud Console)
The frontend implements the persisted Design System ([`design-system/umbrust-studio/MASTER.md`](../../design-system/umbrust-studio/MASTER.md)) calibrated using `ui-ux-pro-max` intelligence for High Density (9/10), High Contrast Developer Dark Theme, and Standard Motion (6/10):
- **Design Tokens & Palette**:
  - Background: `#0F172A` (Slate 900) | Surface Card: `#1B2336` | Border: `#475569` (Slate 600)
  - Accent / Execution Green: `#22C55E` (Emerald 500) | Destructive: `#EF4444` (Red 500)
  - Typography: **JetBrains Mono** (Headers, Code, DOM paths, Regex, Selectors) + **IBM Plex Sans** (Interface body, labels, tooltips).
- **Accessibility & Focus (WCAG 2.2 AAA)**:
  - 2px solid high-contrast visible focus rings (`--color-ring: #FFFFFF`, `outline-offset: 2px`).
  - Text contrast exceeding 7:1 for headers and >4.5:1 for body copy.
  - Zero reliance on color alone: status markers use distinct SVG iconography and explicit badge text labels.
- **Density & Spatial System**: Dense Dashboard scale (`--space-xs: 2px` to `--space-xl: 16px`), 44px minimum touch/hit target boundary, zero horizontal page scrolling.
- **Component Primitives**: Radix UI accessible headless primitives wrapped in `shadcn/ui` with full keyboard navigation and accessible aria-labels.
- **Motion & Micro-Interactions**:
  - Context-aware transitions (`150-300ms`, `ease-out`).
  - Stagger list animations for cluster node cards (`gsap.from('.grid-item', { opacity: 0, y: 16, stagger: 0.06 })`).
  - Strict fallback for `@media (prefers-reduced-motion: reduce)`.
- **Data Visualization & Streaming (D3 / Recharts)**:
  - Streaming area charts with pause/resume controls and live pulse markers for memory RSS & QPS.
  - Anomaly highlight bands for 429/503 rate-limit backoff events and proxy quarantine alerts.
  - Virtualized streaming log terminal (`@tanstack/react-virtual` + `Suspense` skeletons) rendering 100k+ lines at 60fps without main-thread blocking.
- **Studio Flow & Visual Editor**:
  - `@xyflow/react` node graph with 8px snap-to-grid, minimap, zoom controls, and custom typed node handles.
  - Monaco YAML/JSON editor with schema diagnostics, autocompletion, and dual-pane split view.

### Key Deliverables:
1. **`crates/umbrust-ui`**: Rust crate with Axum 0.7 web server, REST API, WebSocket/SSE hub, `sqlx` database layer (SQLite + PostgreSQL), and JWT/Argon2/OIDC authentication.
2. **React 19 SPA (`crates/umbrust-ui/ui`)**: Pre-compiled Vite + Tailwind CSS + shadcn/ui application embedded via `rust-embed`.
   - **Enterprise Cluster Overview**: Live worker node cards (CPU, RSS memory sparklines, active Chromium tabs, proxy quarantine status, Redis queue lag, Bloom filter saturation).
   - **Spider Studio Flow**: `@xyflow/react` node graph bidirectionally synced with Monaco YAML/JSON pipeline editor with real-time JSONSchema validation.
   - **Live Sandboxed DOM Inspector**: Backend-rendered interactive DOM preview with click-to-generate resilient CSS/XPath selectors and live Schema Contract validation.
   - **Job & Run Manager**: Real-time virtualized log stream (`@tanstack/react-virtual`), Dead Letter Queue (DLQ) task inspector, and dataset exporter.
   - **User & RBAC Manager**: Admin dashboard for user accounts, role assignments (`Admin`, `Operator`, `Viewer`), and audit trails.
3. **CLI & Workspace Integration**:
   - `umbrust ui --port 8080 --host 0.0.0.0 --db sqlite:~/.umbrust/studio.db`
   - Docker and Kubernetes manifests updated for UI exposure.

---

## 2. Work Breakdown Structure (WBS) & Milestones

```
Milestone 1: Backend Scaffolding & Pluggable SeaORM Storage (crates/umbrust-ui)
     │
     ├── Task 1.1: Crate scaffold and Cargo.toml dependencies (axum, sea-orm, rust-embed, jsonwebtoken, argon2)
     ├── Task 1.2: SeaORM Entity Models for SQLite & PostgreSQL (users, spiders, crawl_runs, audit_logs)
     └── Task 1.3: Pluggable Storage Trait & Database Connection Pool abstraction
     │
Milestone 2: Security, Auth & 3-Tier RBAC Engine
     │
     ├── Task 2.1: Password hashing (Argon2id) & JWT token generator/validator
     ├── Task 2.2: OIDC / OAuth2 SSO client (Keycloak, GitHub, Google)
     └── Task 2.3: Axum RBAC Middleware Guards (Admin, Operator, Viewer)
     │
Milestone 3: REST API & Real-Time Telemetry Stream
     │
     ├── Task 3.1: REST Endpoints (/api/v1/auth, /api/v1/cluster, /api/v1/spiders, /api/v1/dlq)
     ├── Task 3.2: Sandboxed DOM Inspector Endpoint (/api/v1/inspect/dom)
     └── Task 3.3: WebSocket / SSE Hub backed by Redis Pub/Sub broadcast
     │
Milestone 4: Enterprise React 19 Frontend Web Studio SPA (crates/umbrust-ui/ui)
     │
     ├── Task 4.1: React 19 + Vite + Tailwind + shadcn/ui + Radix UI scaffold with dark/light theme
     ├── Task 4.2: Enterprise Cluster Telemetry Dashboard with sparklines & Redis lag gauges
     ├── Task 4.3: Spider Studio Flow Graph (@xyflow/react) bidirectionally synced with Monaco YAML Editor
     ├── Task 4.4: Interactive Sandboxed DOM Inspector with highlight overlays & selector generator
     ├── Task 4.5: Virtualized Job Run Logs, DLQ Inspector, and RBAC Management Console
     └── Task 4.6: Global Command Palette (Cmd+K) for instant navigation and action triggering
     │
Milestone 5: Single-Binary Asset Embedding & CLI Integration
     │
     ├── Task 5.1: Configure rust-embed in Axum static asset fallback handler
     ├── Task 5.2: Wire `umbrust ui` subcommand in `crates/umbrust-cli`
     └── Task 5.3: Update Dockerfile, Helm charts, and docker-compose.yml
     │
Milestone 6: Verification, Coverage & Pre-Commit Gates
     │
     ├── Task 6.1: Unit & integration tests for all REST/WS routes and RBAC permissions
     ├── Task 6.2: End-to-end headless browser test verifying SPA loads and queries API
     └── Task 6.3: Pass `make gate-check` with 90%+ code coverage
```

---

## 3. UI/UX Component & Design Architecture

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Umbrust Studio Topbar: [Logo] | Cluster: US-East-4 | Live WS: 🟢 (12ms) | Cmd+K | User │
├──────────────┬─────────────────────────────────────────────────────────────────────────┤
│ Navigation   │ [Tab 1: Visual Flow]  [Tab 2: Monaco YAML]  [Tab 3: Live DOM Inspector] │
│ • Dashboard  ├────────────────────────────────────────┬────────────────────────────────┤
│ • Studio     │                                        │ Node Configuration Drawer      │
│ • Jobs       │   [@xyflow/react Pipeline Graph]       │ • Name: Product Price Extractor│
│ • DLQ (3)    │   [Source] ──► [TLS Fetcher (Chrome)]  │ • CSS Selector: .price .amount │
│ • Proxies    │          ──► [DOM Arena Parser]        │ • Schema Guard: Price >= 0.01  │
│ • RBAC Users │          ──► [Schema Guard Contract]   │ • Timeout: 15s                 │
│ • Settings   │          ──► [Redis Cluster Sink]      │ • Retry Backoff: EMA 3x        │
├──────────────┴────────────────────────────────────────┴────────────────────────────────┤
│  Live Stream Footer: [Worker 01: RSS 142MB] [Bloom Saturation: 12.4%] [QPS: 842.1]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

### 3.1. Front-End Technical Specifications
- **Design Tokens**: Zinc color palette (`#09090b` dark background, `#27272a` borders, `#3b82f6` primary accent).
- **Component Primitives**: Radix UI Dropdown, Dialog, Tooltip, Popover, Slider, Tabs, Accordion.
- **Visual Flow Graph**: Custom `@xyflow/react` nodes for `StartURL`, `FetcherConfig` (TLS cipher suite picker), `DomSelector` (visual selector chip), `SchemaGuard` (typed bounds preview), and `DataSink` (Postgres/Redis/JSONL).
- **Log Streamer**: `@tanstack/react-virtual` for buttery smooth 60fps scrolling across 100,000+ log lines with level filtering (INFO, WARN, ERROR, DEBUG).

---

## 4. REST API Specification

```
POST   /api/v1/auth/login                  -> Authenticate with email/password -> JWT token
POST   /api/v1/auth/sso/callback           -> Process OIDC/OAuth2 authorization code
GET    /api/v1/auth/me                     -> Return current user profile and RBAC role

GET    /api/v1/cluster/nodes               -> List active worker pods, RSS, CPU, status
GET    /api/v1/cluster/queues              -> Return Redis Streams lag, DLQ counts, Bloom stats
GET    /api/v1/cluster/proxies             -> Return proxy pool health, success rates, quarantine

GET    /api/v1/spiders                     -> List spider definitions (pagination, search)
POST   /api/v1/spiders                     -> Create new spider pipeline definition
GET    /api/v1/spiders/:id                 -> Get spider YAML config and metadata
PUT    /api/v1/spiders/:id                 -> Update spider YAML config (Operator/Admin only)
DELETE /api/v1/spiders/:id                 -> Delete spider definition (Admin only)
POST   /api/v1/spiders/:id/start           -> Trigger crawl execution job
POST   /api/v1/spiders/:id/pause           -> Pause running crawl execution job
POST   /api/v1/spiders/:id/stop            -> Abort crawl execution job

POST   /api/v1/inspect/dom                 -> Sandboxed fetch URL, return sanitized DOM + element tree
POST   /api/v1/inspect/test-selector       -> Evaluate CSS/XPath against HTML, return extracted matches
POST   /api/v1/inspect/test-schema         -> Verify candidate extracted JSON against Schema Contract

GET    /api/v1/dlq/tasks                   -> List tasks currently in Dead Letter Queue
POST   /api/v1/dlq/retry                   -> Requeue selected DLQ tasks to main stream
POST   /api/v1/dlq/purge                   -> Purge selected DLQ tasks

GET    /api/v1/users                       -> List user accounts (Admin only)
POST   /api/v1/users                       -> Create new user and assign role (Admin only)
PUT    /api/v1/users/:id/role              -> Update user RBAC role (Admin only)

GET    /ws/telemetry                       -> WebSocket bidirectional stream for real-time telemetry
GET    /api/v1/events                      -> Server-Sent Events (SSE) fallback stream
```

---

## 5. Pluggable Storage Trait (`crates/umbrust-ui/src/storage.rs`)

```rust
use async_trait::async_trait;
use uuid::Uuid;
use umbrust_core::error::UmbrustError;

#[async_trait]
pub trait StudioStorage: Send + Sync {
    // Users & Auth
    async fn get_user_by_email(&self, email: &str) -> Result<Option<UserRecord>, UmbrustError>;
    async fn create_user(&self, user: &NewUser) -> Result<UserRecord, UmbrustError>;
    async fn update_user_role(&self, user_id: Uuid, new_role: UserRole) -> Result<(), UmbrustError>;

    // Spider Definitions
    async fn list_spiders(&self, offset: u32, limit: u32) -> Result<Vec<SpiderRecord>, UmbrustError>;
    async fn get_spider(&self, id: Uuid) -> Result<Option<SpiderRecord>, UmbrustError>;
    async fn save_spider(&self, spider: &SpiderRecord) -> Result<SpiderRecord, UmbrustError>;
    async fn delete_spider(&self, id: Uuid) -> Result<(), UmbrustError>;

    // Crawl Runs & Historical Logs
    async fn record_run_start(&self, spider_id: Uuid) -> Result<RunRecord, UmbrustError>;
    async fn record_run_end(&self, run_id: Uuid, items_count: usize, error_count: usize) -> Result<(), UmbrustError>;
    async fn list_runs(&self, spider_id: Option<Uuid>, limit: u32) -> Result<Vec<RunRecord>, UmbrustError>;

    // Audit Logging
    async fn log_audit_event(&self, event: &AuditEvent) -> Result<(), UmbrustError>;
}
```

---

## 6. Verification & Quality Gates

1. **RBAC & Endpoint Tests**: `cargo test -p umbrust-ui` verifies all permission boundaries and error states.
2. **SPA Asset Verification**: `cargo test -p umbrust-ui test_embedded_assets` asserts `index.html` and static JS/CSS bundles are bundled into the binary.
3. **Coverage & Synchronization**: `make gate-check` enforces 90%+ line & branch coverage across all workspace crates with zero linter errors.
