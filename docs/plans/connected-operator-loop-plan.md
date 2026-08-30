# Umbrust Studio GUI: Complete Master Architecture & Multi-Phase Revamp Plan

---

## 1. Executive Summary & Vision

### 1.1 Context & Mission
Umbrust is an enterprise distributed web scraping and extraction engine in Rust (1.78+). The embedded Web Studio (`crates/umbrust-ui`) is its mission-control control plane and visual scraping IDE. 

### 1.2 Vision: The Modern Scraping IDE
Transform Umbrust Studio from isolated telemetry tabs into an **integrated, bi-directional, high-density Scraping IDE & Cluster Control Plane** with zero silent poisoning, live feedback loops, sandboxed visual DOM inspection, and strict enterprise RBAC.

### 1.3 Strategic Phasing Overview

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              PHASING ROADMAP                                │
├─────────────────────────────────────────────────────────────────────────────┤
│ PHASE 1: CONNECTED OPERATOR LOOP (Immediate - High ROI, Zero Regression)    │
│ • Cross-tab deep links (Inspector ➔ Flow ➔ Jobs ➔ DLQ ➔ Inspector)         │
│ • Global tab state retention (CSS-based DOM visibility, no unmount reset)   │
│ • In-canvas Live Test Run execution drawer & node progression               │
│ • Contextual RBAC action gating & tooltips for Viewer roles                 │
│ • Terminal controls: Follow-tail lock, Clear, and filtered export           │
├─────────────────────────────────────────────────────────────────────────────┤
│ PHASE 2: DEEP AST & INTERACTIVE IDE (Visual Builder & Two-Way Sync)         │
│ • Bi-directional Visual Flow Node <-> Monaco YAML AST live synchronization  │
│ • Slide-over Node Property Inspector drawer (Edit URL/Guard without YAML)   │
│ • Schema Guard Contract visual diff viewer (Contract vs Extracted Payload)  │
│ • Pipeline Manager sidebar (browse, duplicate, delete saved SeaORM spiders) │
├─────────────────────────────────────────────────────────────────────────────┤
│ PHASE 3: LIVE SANDBOXED DOM WORKSPACE (Visual Point-and-Click Inspector)    │
│ • Sandboxed visual iframe DOM preview with click-to-derive bounding boxes   │
│ • Heuristic SIMD vector distance relocation parameter tuner                 │
│ • Live RAG markdown extractor playground with token count & schema preview  │
├─────────────────────────────────────────────────────────────────────────────┤
│ PHASE 4: ENTERPRISE TELEMETRY, AUDITING & INFRASTRUCTURE CONTROL            │
│ • Telemetry card drill-down navigation (Click QPS / Lag ➔ Filtered Streams) │
│ • Proxy Pool health manager & manual quarantine release toggles             │
│ • Enterprise Audit Log stream (tracks mutations, role updates, DLQ purges)  │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Global Architecture & Closed-Loop Workflow Map

```
                  ┌────────────────────────────────────────────────────────┐
                  │                 1. DOM INSPECTOR VIEW                  │
                  │  • Live URL Input / Profile Selection                  │
                  │  • SIMD Arena Parsing & Zero-Alloc RAG Markdown        │
                  │  • Candidate Nodes & CSS/XPath Extraction              │
                  │  • [Phase 3]: Visual Iframe Sandbox + Click Bounding   │
                  └───────────────────────────┬────────────────────────────┘
                                              │ 
                                              │ [1-Click: "Send Selector to Active Pipeline"]
                                              ▼
┌──────────────────────────────────────────────────────────────────────────┐
│                          2. STUDIO FLOW IDE                              │
│  • Visual ReactFlow Pipeline Topology                                    │
│  • Monaco YAML Declarative Schema Editor                                 │
│  • [Phase 2]: Live Bi-Directional AST Synchronization                    │
│  • [SourceNode]: Direct "Inspect in DOM Inspector" button                │
│  • [Run Test Batch]: In-Canvas Execution Drawer with live node telemetry │
└──────────────────────┬───────────────────────────────────────────────────┘
                       │
                       │ [Dispatches Run & streams logs]
                       ▼
┌──────────────────────────────────────────────────────────────────────────┐
│                         3. JOBS & LOGS VIEW                              │
│  • High-Throughput Virtualized Log Terminal (@tanstack/react-virtual)    │
│  • Filterable Log Levels (INFO, WARN, ERROR)                             │
│  • Follow-Tail Lock, Clear Terminal, and Filtered JSONL Export           │
│  • Error Log Deep-Links: Click DLQ event -> Jump to Quarantined Task     │
└──────────────────────────────────────────────────────────────────────────┘
                       ▲
                       │ [Correlated Re-queue with CDP Solver]
                       │
┌──────────────────────┴───────────────────────────────────────────────────┐
│                  4. DEAD LETTER QUEUE (DLQ) SUPERVISION                  │
│  • Quarantined Task Cards (Turnstile challenges, HTTP 429 rate limits)   │
│  • [1-Click: "Debug in DOM Inspector"] -> Pre-fills URL + Profile        │
│  • [Phase 2]: Schema Contract Violation Visual Diff Viewer               │
│  • Re-queue with Supervised CDP Chromium Solver                          │
└──────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Phase-by-Phase Technical Specifications

### Phase 1: Connected Operator Loop (Immediate Execution)

#### 1.1 Cross-View Selector Injection (`Inspector` ➔ `Studio Flow`)
- **UX**: DOM Inspector card has a primary action **"Inject into Active Pipeline"**.
- **Behavior**: Prompts or auto-assigns selector field name (e.g. `price`, `title`), switches tab to `studio`, inserts selector into YAML `selectors` block, and adds a `ParserNode` to the visual ReactFlow canvas.
- **Feedback**: Toast notification: `Injected selector into active spider configuration`.

#### 1.2 Direct URL Inspection from Flow Canvas (`Studio Flow` ➔ `Inspector`)
- **UX**: `SourceNode` on the visual canvas includes an **"Inspect URL"** button (<Search className="w-3 h-3" />).
- **Behavior**: Clicking sets `targetUrl` in DOM Inspector, switches tab to `inspector`, and triggers inspection.

#### 1.3 DLQ Anti-Bot Challenge Debugging (`DLQ` ➔ `Inspector`)
- **UX**: DLQ task card displays **"Debug in Inspector"** alongside "Re-queue".
- **Behavior**: Transfers quarantined URL and TLS profile (`chrome`/`firefox`) to Inspector, switches tab, and triggers DOM analysis to inspect anti-bot challenge state.

#### 1.4 Global Tab State Retention (Zero Unmount Loss)
- **UX**: Switching between tabs never resets form inputs, inspection trees, Monaco code, or log filter terms.
- **Architecture**: Keep views mounted using CSS display toggling (`hidden` / `block`) in `App.tsx` instead of conditional JSX unmounting.

#### 1.5 In-Canvas Live Test Execution Drawer (`Studio Flow`)
- **UX**: Clicking **"Run Test Batch"** opens an inline bottom drawer inside the Flow Editor.
- **Behavior**: Displays node step progression:
  `[Source: OK] ➔ [BoringTLS: 200 OK (JA4 Match)] ➔ [Arena DOM: 0.08ms] ➔ [Guard: Passed] ➔ [Sink: Redis Stream]`.
- Provides 1-click jump to full log stream in `Jobs`.

#### 1.6 Contextual RBAC Action Gating
- **UX**: When logged in as `Viewer`, mutation actions (`Run Test Batch`, `Save Pipeline`, `Re-queue DLQ`, `Purge`, `Update Role`) are visibly disabled (`opacity-50 cursor-not-allowed`) with informative tooltips: `Operator or Admin role required`.

#### 1.7 Virtualized Log Terminal Controls
- **UX**: Add sticky "Follow Tail" toggle, "Clear Terminal", and "Export Filtered Logs" to `JobsView`.

---

### Phase 2: Deep AST & Interactive IDE

#### 2.1 Bi-Directional AST Synchronization (Visual Canvas <-> Monaco YAML)
- **Engine**: Implement robust YAML/AST parser in TypeScript.
  - Adding/connecting nodes in ReactFlow updates `spider-config.yaml` in real time.
  - Editing YAML in Monaco updates node topology and connection edges automatically with debounced AST parsing (300ms).
- **Safety**: Syntax errors in Monaco do not destroy visual node layout; displays inline lint marker and error badge.

#### 2.2 Slide-Over Node Property Drawer
- **UX**: Clicking any node on ReactFlow canvas opens a dedicated slide-over panel on the right.
- **Capabilities**:
  - `SourceNode`: Edit Start URLs, Concurrency, and Download Timeouts.
  - `FetcherNode`: Select TLS Fingerprint (`Chrome128`, `Firefox124`, `Safari17`), DoH Resolver (`Cloudflare`, `Google`), HTTP/2 settings.
  - `ParserNode`: Configure CSS/XPath selectors and SIMD arena settings.
  - `GuardNode`: Configure typed Schema Guard rules (`f64`, `min`, `max`, `regex`, `min_length`).
  - `BrowserSolverNode`: Toggle Turnstile / Cloudflare CDP headless automation.

#### 2.3 Schema Contract Diff Viewer (Zero Silent Poisoning)
- **UX**: When a task is quarantined in DLQ due to `SchemaInvariantViolated`, clicking the task expands a visual side-by-side JSON diff:
  - *Left Pane*: Expected Schema Contract definition (`price: f64, range: 0.01..100000.0`).
  - *Right Pane*: Extracted candidate payload (`price: "Out of Stock"`).
  - *Highlight*: Red highlight on offending field with error message.

#### 2.4 Pipeline Management Sidebar
- **UX**: Drawer in Studio Flow allowing operators to browse, create, duplicate, rename, and delete spider pipelines saved in SeaORM.

---

### Phase 3: Live Sandboxed DOM Workspace

#### 3.1 Sandboxed Visual Iframe Preview Panel
- **UX**: DOM Inspector includes a toggleable "Visual Preview" split-pane rendering the target page inside a sandboxed iframe.
- **Interactivity**: Hovering over rendered elements highlights the DOM bounding box; clicking an element derives the optimal CSS selector and XPath expression automatically.

#### 3.2 Heuristic SIMD Distance Relocation Tuner
- **UX**: Interactive slider for minimum similarity threshold (`0.00` to `1.00`, default `0.65`).
- **Real-Time Simulation**: Shows which DOM nodes would be matched or rejected as the threshold moves.

#### 3.3 Live RAG Markdown Extractor Playground
- **UX**: Real-time side-by-side view of raw HTML vs Zero-Alloc RAG Markdown output.
- **Metrics**: Live token count estimator, compression ratio, and extraction latency benchmark.

---

### Phase 4: Enterprise Telemetry, Auditing & Infra Control

#### 4.1 Telemetry Drill-Down Navigation
- **UX**: All Overview metric cards are interactive navigation triggers:
  - Click `Active Tokio Workers` ➔ Opens Jobs view filtered to worker pod threads.
  - Click `Redis Streams Lag` ➔ Opens DLQ / Consumer group stream status.
  - Click `Quarantined Proxies` ➔ Opens Proxy Pool manager filtered to quarantined IP addresses.

#### 4.2 Proxy Pool Health & Quarantine Manager
- **UX**: Dedicated Proxy Health drawer under Overview Dashboard.
- **Controls**: Inspect latency per proxy exit, view HTTP 429 backoff countdowns, and manually force-release proxies from quarantine.

#### 4.3 Enterprise RBAC Audit Trail Log
- **UX**: Live audit log stream under `RbacView` recording:
  - User logins & token issuances.
  - Spider pipeline creations, updates, and deletions.
  - Crawl run start / stop actions.
  - DLQ task purges and re-queues.

---

## 4. Implementation Matrix & Phased Delivery

```
┌─────────┬──────────────────────────────────────────┬──────────────┬──────────────┐
│ Phase   │ Key Deliverables                         │ Target Files │ Verification │
├─────────┼──────────────────────────────────────────┼──────────────┼──────────────┤
│ Phase 1 │ • Cross-View Deep Links                  │ App.tsx      │ Vitest       │
│         │ • Tab State Retention                    │ DomInspect.  │ Playwright   │
│         │ • In-Canvas Run Drawer                   │ StudioFlow   │ Gate-Check   │
│         │ • Contextual Viewer RBAC                 │ DlqView      │              │
│         │ • Log Terminal Controls                  │ JobsView     │              │
├─────────┼──────────────────────────────────────────┼──────────────┼──────────────┤
│ Phase 2 │ • Bi-directional AST Sync                │ StudioFlow   │ AST Unit     │
│         │ • Node Properties Side-Drawer            │ FlowNodes    │ Vitest       │
│         │ • DLQ Schema Contract Diff Viewer        │ DlqView      │ SIT Tests    │
│         │ • Pipeline Manager Drawer                │ App.tsx      │              │
├─────────┼──────────────────────────────────────────┼──────────────┼──────────────┤
│ Phase 3 │ • Sandboxed DOM Iframe & Bounding Box    │ DomInspect.  │ Playwright   │
│         │ • SIMD Similarity Distance Slider        │ inspector.rs │ DOM Tests    │
│         │ • RAG Markdown Playground & Token Metric │ routes.rs    │              │
├─────────┼──────────────────────────────────────────┼──────────────┼──────────────┤
│ Phase 4 │ • Telemetry Card Drill-Down Navigation   │ Overview     │ Telemetry    │
│         │ • Smart Proxy Quarantine Manager         │ proxy.rs     │ Stream Tests │
│         │ • Security Audit Trail Event Stream      │ auth.rs      │ RBAC Tests   │
└─────────┴──────────────────────────────────────────┴──────────────┴──────────────┘
```

---

## 5. Security, Performance & Code Quality Mandates

### 5.1 Security Best Practices
1. **Zero Client Trust**: All mutations validate JWT claims on backend (`can_write_spiders()`, `can_execute_spiders()`). UI disabling is UX assistance, not a security boundary.
2. **XSS & DOM Sanitization**: All extracted text and RAG markdown previews are escaped; iframe sandboxing enforces `sandbox="allow-same-origin"`.
3. **Safe Parameter Parsing**: Parameterize all database operations via SeaORM.

### 5.2 Performance Benchmarks
1. **Virtualization**: Maintain 60fps rendering during 10,000+ line log bursts using `@tanstack/react-virtual`.
2. **Memoization**: Wrap ReactFlow nodes and XYFlow custom handles in `React.memo` and stable `useCallback` hooks.
3. **Bundle Footprint**: Zero unvetted dependencies; keep asset bundle size strictly optimized.

---

## 6. Verification & Quality Gates

Before concluding each phase:
```bash
# Rust Quality Gate
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUST_BACKTRACE=1 cargo test --workspace --all-targets

# Frontend Quality Gate
cd crates/umbrust-ui/ui && npm test && npm run build

# Comprehensive System Gate
make gate-check
```

---

## 7. Execution Protocol

Phase 1 starts immediately as the foundation, followed sequentially by Phase 2, Phase 3, and Phase 4.
