import { Node, Edge } from '@xyflow/react';

export interface ParsedSpiderConfig {
  version?: number;
  spider_name?: string;
  concurrency?: number;
  download_timeout_secs?: number;
  tls_profile?: string;
  impersonate_http2?: boolean;
  doh_resolver?: string;
  start_urls?: string[];
  selectors?: Record<string, string>;
  schema_guard?: Record<string, { type: string; min?: number; max?: number; min_length?: number; regex?: string }>;
  anti_bot?: {
    cdp_turnstile_solver?: boolean;
    quarantine_backoff_secs?: number;
  };
  export?: {
    format?: string;
    sink?: string;
  };
}

/**
 * Fast zero-dependency YAML parser tailored for Umbrust spider configurations.
 * Guarantees zero runtime dependencies and predictable structural AST conversion.
 */
export function parseSpiderYaml(yamlText: string): ParsedSpiderConfig {
  const config: ParsedSpiderConfig = {
    version: 1,
    spider_name: 'Enterprise Store Catalog',
    concurrency: 16,
    download_timeout_secs: 15,
    tls_profile: 'chrome_128',
    impersonate_http2: true,
    doh_resolver: 'cloudflare',
    start_urls: [],
    selectors: {},
    schema_guard: {},
    anti_bot: { cdp_turnstile_solver: false, quarantine_backoff_secs: 45 },
    export: { format: 'jsonl', sink: 'redis://127.0.0.1:6379/stream:tasks' },
  };

  const lines = yamlText.split('\n');
  let currentSection: string | null = null;
  let currentGuardField: string | null = null;

  for (let i = 0; i < lines.length; i++) {
    const rawLine = lines[i];
    const trimmed = rawLine.trim();

    if (!trimmed || trimmed.startsWith('#')) {
      continue;
    }

    const indent = rawLine.search(/\S/);

    if (indent === 0 && trimmed.endsWith(':')) {
      currentSection = trimmed.slice(0, -1);
      currentGuardField = null;
      continue;
    }

    if (indent === 0 && trimmed.includes(':')) {
      currentSection = null;
      currentGuardField = null;
      const [key, ...valParts] = trimmed.split(':');
      const val = valParts.join(':').trim().replace(/^["']|["']$/g, '');
      const k = key.trim();

      if (k === 'version') config.version = parseInt(val, 10) || 1;
      else if (k === 'spider_name') config.spider_name = val;
      else if (k === 'concurrency') config.concurrency = parseInt(val, 10) || 16;
      else if (k === 'download_timeout_secs') config.download_timeout_secs = parseInt(val, 10) || 15;
      else if (k === 'tls_profile') config.tls_profile = val;
      else if (k === 'impersonate_http2') config.impersonate_http2 = val === 'true';
      else if (k === 'doh_resolver') config.doh_resolver = val;
      continue;
    }

    // Process nested sections
    if (currentSection === 'start_urls') {
      if (trimmed.startsWith('-')) {
        const url = trimmed.replace(/^-\s*/, '').replace(/^["']|["']$/g, '');
        if (url) config.start_urls?.push(url);
      }
    } else if (currentSection === 'selectors') {
      if (trimmed.includes(':')) {
        const [field, ...valParts] = trimmed.split(':');
        const sel = valParts.join(':').trim().replace(/^["']|["']$/g, '');
        if (field && config.selectors) {
          config.selectors[field.trim()] = sel;
        }
      }
    } else if (currentSection === 'schema_guard') {
      if (indent === 2 && trimmed.endsWith(':')) {
        currentGuardField = trimmed.slice(0, -1);
        if (config.schema_guard && currentGuardField) {
          config.schema_guard[currentGuardField] = { type: 'string' };
        }
      } else if (indent >= 4 && currentGuardField && config.schema_guard) {
        const [k, ...vParts] = trimmed.split(':');
        const val = vParts.join(':').trim().replace(/^["']|["']$/g, '');
        const rule = config.schema_guard[currentGuardField];
        if (rule) {
          if (k.trim() === 'type') rule.type = val;
          if (k.trim() === 'min') rule.min = parseFloat(val);
          if (k.trim() === 'max') rule.max = parseFloat(val);
          if (k.trim() === 'min_length') rule.min_length = parseInt(val, 10);
          if (k.trim() === 'regex') rule.regex = val;
        }
      }
    } else if (currentSection === 'anti_bot') {
      const [k, ...vParts] = trimmed.split(':');
      const val = vParts.join(':').trim().replace(/^["']|["']$/g, '');
      if (config.anti_bot) {
        if (k.trim() === 'cdp_turnstile_solver') config.anti_bot.cdp_turnstile_solver = val === 'true';
        if (k.trim() === 'quarantine_backoff_secs') config.anti_bot.quarantine_backoff_secs = parseInt(val, 10) || 45;
      }
    } else if (currentSection === 'export') {
      const [k, ...vParts] = trimmed.split(':');
      const val = vParts.join(':').trim().replace(/^["']|["']$/g, '');
      if (config.export) {
        if (k.trim() === 'format') config.export.format = val;
        if (k.trim() === 'sink') config.export.sink = val;
      }
    }
  }

  if (!config.start_urls || config.start_urls.length === 0) {
    config.start_urls = ['https://store.example.com/catalog'];
  }

  return config;
}

/**
 * Converts AST configuration into ReactFlow Node and Edge definitions.
 */
export function astToFlowElements(
  config: ParsedSpiderConfig,
  onInspectUrl?: (url: string) => void
): { nodes: Node[]; edges: Edge[] } {
  const nodes: Node[] = [];
  const edges: Edge[] = [];

  // 1. Source Node
  const startUrl = config.start_urls?.[0] || 'https://store.example.com/catalog';
  nodes.push({
    id: 'node-source',
    type: 'sourceNode',
    position: { x: 40, y: 30 },
    data: {
      label: config.spider_name || 'Start URLs',
      sublabel: startUrl,
      badge: `Concurrency: ${config.concurrency || 16} Tasks`,
      onInspectUrl,
    },
  });

  // 2. Fetcher Node
  const tls = config.tls_profile || 'chrome_128';
  nodes.push({
    id: 'node-fetcher',
    type: 'fetcherNode',
    position: { x: 40, y: 150 },
    data: {
      label: 'BoringTLS Impersonator',
      sublabel: `${tls.toUpperCase()} Profile • HTTP/2 ALPN`,
      badge: `DoH: ${config.doh_resolver || 'cloudflare'}`,
    },
  });
  edges.push({
    id: 'e-source-fetcher',
    source: 'node-source',
    target: 'node-fetcher',
    animated: true,
    style: { stroke: '#22C55E', strokeWidth: 2 },
  });

  // 3. Optional CDP Solver Node
  let lastNodeId = 'node-fetcher';
  let yOffset = 270;

  if (config.anti_bot?.cdp_turnstile_solver) {
    nodes.push({
      id: 'node-cdp',
      type: 'browserSolverNode',
      position: { x: 40, y: yOffset },
      data: {
        label: 'Turnstile CDP Solver',
        sublabel: 'Headless Chromium anti-bot bypass',
        badge: `Backoff: ${config.anti_bot.quarantine_backoff_secs || 45}s`,
      },
    });
    edges.push({
      id: `e-${lastNodeId}-cdp`,
      source: lastNodeId,
      target: 'node-cdp',
      animated: true,
      style: { stroke: '#EC4899', strokeWidth: 2 },
    });
    lastNodeId = 'node-cdp';
    yOffset += 120;
  }

  // 4. Parser Node
  const selectorCount = Object.keys(config.selectors || {}).length;
  nodes.push({
    id: 'node-parser',
    type: 'parserNode',
    position: { x: 40, y: yOffset },
    data: {
      label: 'Zero-Copy Arena DOM',
      sublabel: `Selectors: ${selectorCount} configured rules`,
      badge: 'Arena Latency: 0.08ms (SIMD)',
    },
  });
  edges.push({
    id: `e-${lastNodeId}-parser`,
    source: lastNodeId,
    target: 'node-parser',
    animated: true,
    style: { stroke: '#38BDF8', strokeWidth: 2 },
  });
  lastNodeId = 'node-parser';
  yOffset += 120;

  // 5. Guard Node
  const guardCount = Object.keys(config.schema_guard || {}).length;
  nodes.push({
    id: 'node-guard',
    type: 'guardNode',
    position: { x: 40, y: yOffset },
    data: {
      label: 'Zero-Poison Schema Guard',
      sublabel: `Guards: ${guardCount > 0 ? `${guardCount} Contract Rules` : 'Strict Type Invariant'}`,
      badge: '0% Silent Poisoning Rejection',
    },
  });
  edges.push({
    id: `e-${lastNodeId}-guard`,
    source: lastNodeId,
    target: 'node-guard',
    animated: true,
    style: { stroke: '#A855F7', strokeWidth: 2 },
  });
  lastNodeId = 'node-guard';
  yOffset += 120;

  // 6. Sink Node
  nodes.push({
    id: 'node-sink',
    type: 'sinkNode',
    position: { x: 40, y: yOffset },
    data: {
      label: 'Cluster Stream Sink',
      sublabel: config.export?.sink || 'redis://127.0.0.1:6379/stream:tasks',
      badge: `Format: ${(config.export?.format || 'jsonl').toUpperCase()}`,
    },
  });
  edges.push({
    id: `e-${lastNodeId}-sink`,
    source: lastNodeId,
    target: 'node-sink',
    animated: true,
    style: { stroke: '#06B6D4', strokeWidth: 2 },
  });

  return { nodes, edges };
}

/**
 * Converts AST configuration back into formatted declarative YAML.
 */
export function astToSpiderYaml(config: ParsedSpiderConfig): string {
  let yaml = `version: ${config.version || 1}\n`;
  yaml += `spider_name: "${config.spider_name || 'Enterprise Store Catalog'}"\n`;
  yaml += `concurrency: ${config.concurrency || 16}\n`;
  yaml += `download_timeout_secs: ${config.download_timeout_secs || 15}\n\n`;

  yaml += `tls_profile: "${config.tls_profile || 'chrome_128'}"\n`;
  yaml += `impersonate_http2: ${config.impersonate_http2 !== false}\n`;
  yaml += `doh_resolver: "${config.doh_resolver || 'cloudflare'}"\n\n`;

  yaml += `start_urls:\n`;
  for (const url of config.start_urls || ['https://store.example.com/catalog']) {
    yaml += `  - "${url}"\n`;
  }
  yaml += '\n';

  yaml += `selectors:\n`;
  const selectors = config.selectors || {};
  if (Object.keys(selectors).length === 0) {
    yaml += `  container: ".product-card"\n`;
    yaml += `  title: "h2.title"\n`;
    yaml += `  price: ".pricing .amount"\n`;
  } else {
    for (const [k, v] of Object.entries(selectors)) {
      yaml += `  ${k}: "${v}"\n`;
    }
  }
  yaml += '\n';

  yaml += `schema_guard:\n`;
  const guards = config.schema_guard || {};
  if (Object.keys(guards).length === 0) {
    yaml += `  price:\n    type: "f64"\n    min: 0.01\n    max: 100000.0\n`;
    yaml += `  title:\n    type: "string"\n    min_length: 1\n`;
  } else {
    for (const [field, rules] of Object.entries(guards)) {
      yaml += `  ${field}:\n`;
      yaml += `    type: "${rules.type || 'string'}"\n`;
      if (rules.min !== undefined) yaml += `    min: ${rules.min}\n`;
      if (rules.max !== undefined) yaml += `    max: ${rules.max}\n`;
      if (rules.min_length !== undefined) yaml += `    min_length: ${rules.min_length}\n`;
      if (rules.regex) yaml += `    regex: "${rules.regex}"\n`;
    }
  }
  yaml += '\n';

  yaml += `anti_bot:\n`;
  yaml += `  cdp_turnstile_solver: ${config.anti_bot?.cdp_turnstile_solver || false}\n`;
  yaml += `  quarantine_backoff_secs: ${config.anti_bot?.quarantine_backoff_secs || 45}\n\n`;

  yaml += `export:\n`;
  yaml += `  format: "${config.export?.format || 'jsonl'}"\n`;
  yaml += `  sink: "${config.export?.sink || 'redis://127.0.0.1:6379/stream:tasks'}"\n`;

  return yaml;
}
