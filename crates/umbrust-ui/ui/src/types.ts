export type TabType = 'overview' | 'studio' | 'inspector' | 'jobs' | 'dlq' | 'rbac';

export interface TelemetryState {
  qps: number;
  activeNodes: number;
  activeTabs: number;
  redisLag: number;
  bloomSaturationPct: number;
  healthyProxies: number;
  quarantinedProxies: number;
  wsConnected: boolean;
  latencyMs: number;
}

export interface TelemetryHistoryPoint {
  time: string;
  qps: number;
  rss: number;
  lag: number;
  latency: number;
}

export interface SpiderItem {
  id: string;
  name: string;
  config_yaml: string;
  created_at: string;
  author_id?: string;
}

export interface SpiderRunItem {
  id: string;
  spider_id: string;
  status: 'running' | 'completed' | 'failed' | 'paused';
  items_scraped: number;
  error_rate: number;
  started_at: string;
  completed_at?: string;
  duration?: string;
}

export interface DLQTask {
  id: string;
  task_id: string;
  url: string;
  spider_id: string;
  attempts: number;
  max_attempts: number;
  reason: string;
  quarantined_at: string;
  payload_json?: string;
}

export type UserRole = 'Admin' | 'Operator' | 'Viewer';

export interface UserAccount {
  id: string;
  email: string;
  role: UserRole;
  auth_provider: string;
  created_at: string;
  last_active: string;
}

export interface DomNodeData {
  tag: string;
  id?: string;
  class?: string;
  text_preview: string;
  suggested_css: string;
  suggested_xpath: string;
  simd_similarity?: number;
}

export interface DomInspectionResult {
  url: string;
  status: number;
  title: string | null;
  clean_markdown: string;
  raw_html?: string;
  sample_nodes: DomNodeData[];
}

export interface LogEntry {
  id: string;
  timestamp: string;
  level: 'INFO' | 'WARN' | 'ERROR' | 'DEBUG';
  target: string;
  message: string;
}

export interface InjectedSelectorPayload {
  selector: string;
  fieldKey: string;
}

export interface InspectorRequest {
  url: string;
  profile?: string;
  autoRun?: boolean;
}

export interface ExecutionStep {
  id: string;
  name: string;
  status: 'pending' | 'running' | 'completed' | 'failed';
  detail?: string;
  durationMs?: number;
}

export interface ExecutionRunState {
  runId: string | null;
  active: boolean;
  steps: ExecutionStep[];
  outputSummary?: string;
  error?: string;
}

