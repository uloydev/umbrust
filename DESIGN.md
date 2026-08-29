---
version: alpha
name: Umbrust Studio
description: Enterprise Web Studio and Real-Time Scraping Control Plane
colors:
  primary: "#1E293B"
  on-primary: "#FFFFFF"
  secondary: "#334155"
  on-secondary: "#FFFFFF"
  accent: "#22C55E"
  on-accent: "#0F172A"
  background: "#0F172A"
  foreground: "#F8FAFC"
  card: "#1B2336"
  card-foreground: "#F8FAFC"
  muted: "#272F42"
  muted-foreground: "#94A3B8"
  border: "#475569"
  destructive: "#EF4444"
  on-destructive: "#000000"
  ring: "#FFFFFF"
typography:
  display-lg:
    fontFamily: JetBrains Mono
    fontSize: 32px
    fontWeight: 700
    lineHeight: 1.2
  headline-md:
    fontFamily: JetBrains Mono
    fontSize: 20px
    fontWeight: 600
    lineHeight: 1.3
  body-md:
    fontFamily: IBM Plex Sans
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.5
  body-sm:
    fontFamily: IBM Plex Sans
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
  code-sm:
    fontFamily: JetBrains Mono
    fontSize: 12px
    fontWeight: 500
    lineHeight: 1.4
rounded:
  sm: 2px
  md: 4px
  lg: 8px
  full: 9999px
spacing:
  xs: 2px
  sm: 4px
  md: 8px
  lg: 12px
  xl: 16px
  "2xl": 24px
  "3xl": 32px
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.md}"
    padding: 8px
  card-surface:
    backgroundColor: "{colors.card}"
    textColor: "{colors.card-foreground}"
    rounded: "{rounded.lg}"
    padding: 16px
---

## Overview

Umbrust Studio is an enterprise cloud control plane and visual scraping IDE. The interface prioritizes high information density, terminal-grade precision, and high-contrast telemetry visualization for large-scale distributed crawling operations.

## Colors

The color system is rooted in dark slate surfaces with high-visibility signal accents for real-time cluster telemetry and execution state.

- **Primary (`#1E293B`):** Deep slate used for container chrome, toolbar backgrounds, and structural framing.
- **Secondary (`#334155`):** Mid-tone slate for interactive controls, secondary buttons, and active tabs.
- **Accent / Execution (`#22C55E`):** Bright emerald green dedicated to active crawler execution, passing schema guards, and healthy telemetry pulses.
- **Background (`#0F172A`):** Deep obsidian slate providing the foundational dark canvas for high-density dashboards.
- **Foreground (`#F8FAFC`):** Crisp off-white ensuring WCAG AAA legibility across code blocks and metrics.
- **Card (`#1B2336`):** Elevated slate surface for worker node metric cards and flow canvas drawers.
- **Muted (`#272F42`):** Low-contrast surface for inactive states, table row hover, and recessed panels.
- **Border (`#475569`):** High-contrast structural dividers framing resizable panes and flow graph nodes.
- **Destructive (`#EF4444`):** Red alert indicator for Dead Letter Queue (DLQ) task failures, proxy quarantine, and process OOM spikes.

## Typography

The type scale combines a fixed-width monospace font for technical data and a clean humanist sans-serif for interface hierarchy.

- **JetBrains Mono:** Used for headlines, code editors, DOM selector paths, JSON schemas, XPath expressions, and live metrics counters.
- **IBM Plex Sans:** Used for body copy, form labels, tooltips, dialogs, and navigation hierarchy.

## Layout

The spatial layout is engineered for high information density with an 8px grid foundation.

- **Collapsible Rails:** Left sidebar navigates between Dashboard, Studio Flow, Jobs, DLQ, and RBAC Management.
- **Split Workspaces:** Dual-pane layout pairs the visual pipeline flow graph on the left with Monaco YAML configuration on the right.
- **Density Scale:** Dense spacing tokens range from 2px (`--space-xs`) for inline icon chips to 16px (`--space-xl`) for panel boundaries.

## Elevation & Depth

Visual hierarchy is established through layered slate backgrounds and high-contrast borders rather than diffuse drop shadows.

- **Base Layer (`#0F172A`):** Workspace background and viewport canvas.
- **Card Layer (`#1B2336`):** Metric panels and node cards bounded by 1px solid `#475569` borders.
- **Floating Overlays:** Command palette (`Cmd+K`), dropdown menus, and DOM element selector popovers use solid dark fills with crisp `#475569` boundaries and subtle lift.

## Shapes

Interactive and structural elements utilize precise, engineered corner radii.

- **Containers & Panels:** 8px radius (`rounded.lg`) for telemetry cards and modal dialogs.
- **Interactive Controls:** 4px radius (`rounded.md`) for action buttons, inputs, tabs, and flow node handles.
- **Badges & Status Pills:** Full pill radius (`rounded.full`) for live WebSocket pulse indicators and worker health tags.

## Components

- **Buttons:** Primary buttons use `#22C55E` with `#0F172A` text for high-visibility actions (Start Spider, Run Query). Secondary buttons use `#334155` with `#FFFFFF` text.
- **Visual Flow Nodes:** Drag-and-drop pipeline blocks with `#1B2336` fill, `#475569` border, and typed color-coded connection ports (Source, Fetcher, Parser, Guard, Sink).
- **DOM Inspector:** Sandboxed preview panel rendering interactive element bounding boxes with click-to-derive CSS/XPath chips.
- **Log Streamer:** Virtualized high-throughput log terminal with color-coded severity markers (INFO, WARN, ERROR) and monospace formatting.

## Do's and Don'ts

- Do use JetBrains Mono for all CSS selectors, URLs, XPath queries, and latency numbers.
- Do keep status badges and health indicators color-coded to semantic states (Green = Healthy, Red = DLQ/Error, Amber = Quarantined).
- Do provide visible focus rings (`#FFFFFF`) on all keyboard-interactive elements.
- Don't use emoji as status icons; use vector SVGs (Lucide).
- Don't apply diffuse blur shadows on dark panels; use border contrast and tonal layer separation.
- Don't allow text lines to wrap within compact metric chips and code badges.
