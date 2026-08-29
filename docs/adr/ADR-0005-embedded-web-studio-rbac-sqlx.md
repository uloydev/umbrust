# ADR-0005: Embedded Web Studio, Multi-User RBAC, and Pluggable SeaORM Storage

**Status**: Accepted  
**Date**: 2026-08-29  
**Authors**: Umbrust Systems Architecture Team

---

## 1. Context and Problem Statement

Umbrust has established high-throughput scraping, low-level TLS impersonation, and Redis Streams cluster coordination. However, operators and AI workflow developers need an interactive web interface to:
1. Visually monitor multi-node worker clusters in real time (RSS, active tabs, Redis lag, Bloom saturation, proxy health).
2. Inspect live DOM elements and automatically generate resilient CSS/XPath selectors.
3. Design and test scraping pipelines visually (visual node flow graph) and declaratively (YAML/JSON).
4. Manage multi-user access securely with Role-Based Access Control (RBAC) and enterprise SSO (OIDC/OAuth2).
5. Persist run histories, audit logs, and spider configurations across pluggable storage backends (SQLite for local/edge and PostgreSQL for distributed clusters).

---

## 2. Decision Drivers

- **Zero External Production Dependencies**: The Web UI must compile into the single binary (`umbrust ui`) using `rust-embed` so Kubernetes pods and local users do not require Node.js/npm in production.
- **Security & Multi-Tenant Safety**: Full 3-tier RBAC (`Admin`, `Operator`, `Viewer`) with Argon2 local password hashing, JWT sessions, and optional OIDC/OAuth2 SSO (Keycloak, GitHub, Google).
- **Zero Poisoning DOM Inspection**: Sandboxed backend DOM inspector fetching target pages via `umbrust-net` / `umbrust-browser` and rendering bounding boxes on the frontend, eliminating security vulnerabilities and CORS issues from client-side iframes.
- **Pluggable Storage via SeaORM**: Type-safe async ORM entity layer (`sea-orm`) abstracting SQLite (embedded zero-config) and PostgreSQL (high-availability cluster storage) without raw SQL string fragmentation.
- **Sub-Second Telemetry**: WebSocket and Server-Sent Events (SSE) broadcasting cluster state backed by Redis Pub/Sub.

---

## 3. Decision

We will introduce a dedicated workspace crate: **`crates/umbrust-ui`** and extend `crates/umbrust-cli` with the `umbrust ui` subcommand.

### System Architecture Topology

```
┌────────────────────────────────────────────────────────────────────────┐
│               Umbrust Web Studio UI (React 19 SPA)                     │
│ • Visual Flow Pipeline Builder (@xyflow/react)                         │
│ • Monaco YAML/JSON Configuration Editor                                │
│ • Sandboxed Live DOM Element Picker & Selector Derivation              │
│ • Real-time Cluster Observability Dashboard (Lucide + Recharts)        │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │ HTTP / WebSocket (JWT Authenticated)
                                    ▼
┌────────────────────────────────────────────────────────────────────────┐
│             crates/umbrust-ui (Axum 0.7 Web Server Engine)             │
│ • rust-embed Embedded Static Asset Server                              │
│ • RBAC Guard Middleware (Admin / Operator / Viewer)                    │
│ • Argon2 Password & OIDC/OAuth2 SSO Identity Provider                  │
│ • Live Sandboxed Inspector Controller (BoringTLS & CDP Fetch)          │
│ • Redis Pub/Sub WebSocket / SSE Broadcast Hub                          │
└──────────────────┬────────────────────────────────┬────────────────────┘
                   │                                │
        ┌──────────┴──────────┐                     ▼
        ▼                     ▼          ┌───────────────────────────────┐
┌───────────────┐     ┌───────────────┐  │        Umbrust Engine         │
│  SQLite DB    │     │ PostgreSQL DB │  │ • umbrust-net (TLS / DoH)     │
│ (Local / Edge)│     │   (Cluster)   │  │ • umbrust-dom (Arena Select)  │
│  via SeaORM   │     │  via SeaORM   │  │ • umbrust-browser (CDP / RSS) │
└───────────────┘     └───────────────┘  │ • umbrust-spider (Scheduler)  │
                                         │ • umbrust-cluster (Redis/DLQ) │
                                         └───────────────────────────────┘
```

---

## 4. Detailed Design Specifications

### 4.1. RBAC Permissions Matrix

| Permission Key | Admin | Operator | Viewer | Description |
| :--- | :---: | :---: | :---: | :--- |
| `cluster:read` | ✓ | ✓ | ✓ | View live worker nodes, RSS, and Prometheus metrics |
| `spiders:read` | ✓ | ✓ | ✓ | View spider definitions, YAML configs, and run history |
| `exports:read` | ✓ | ✓ | ✓ | Download exported datasets (JSONL, CSV, Parquet) |
| `spiders:execute` | ✓ | ✓ | ✗ | Start, pause, resume, and abort spider crawl jobs |
| `inspect:dom` | ✓ | ✓ | ✗ | Trigger on-demand sandboxed DOM inspection and selector generator |
| `spiders:write` | ✓ | ✓ | ✗ | Create, edit, and delete spider workflow definitions |
| `dlq:manage` | ✓ | ✓ | ✗ | Retry or purge Dead Letter Queue (DLQ) task items |
| `proxies:write` | ✓ | ✗ | ✗ | Add, remove, and quarantine proxy endpoints |
| `users:manage` | ✓ | ✗ | ✗ | Create users, assign RBAC roles, and manage SSO configs |
| `system:config` | ✓ | ✗ | ✗ | Modify global cluster queue, database, and telemetry settings |

### 4.2. Database Entity Models (SeaORM ActiveModel)

Entity models mapped identically across SQLite & PostgreSQL:
1. `User`: `id (Uuid)`, `email (String)`, `password_hash (String)`, `role (Enum)`, `created_at (DateTimeUtc)`.
2. `SpiderDefinition`: `id (Uuid)`, `name (String)`, `config_yaml (String)`, `created_by (Uuid)`, `version (u32)`, `created_at (DateTimeUtc)`.
3. `CrawlRun`: `id (Uuid)`, `spider_id (Uuid)`, `status (String)`, `items_scraped (u64)`, `errors_count (u64)`, `started_at`, `ended_at`.
4. `AuditLog`: `id (Uuid)`, `user_id (Uuid)`, `action (String)`, `resource_type (String)`, `resource_id (String)`, `metadata_json (String)`, `created_at`.

---

## 5. Consequences and Trade-Offs

### Positive
- **Single Artifact Operations**: Complete web control plane runs out of the box in the same static binary.
- **Production Enterprise Grade**: Multi-tenant RBAC and audit logging satisfy SOC2 and compliance requirements.
- **Zero Poisoning Safeguard**: The visual studio integrates `umbrust-dom` schema validation directly into the flow graph.

### Negative
- Binary size increases by ~5MB due to embedded pre-compiled React SPA assets.
- `sqlx` adds compile-time verification step for SQL queries.
