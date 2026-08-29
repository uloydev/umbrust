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

export interface SpiderItem {
  id: string;
  name: string;
  config_yaml: string;
  created_at: string;
}

export interface DomNodeData {
  tag: string;
  id?: string;
  class?: string;
  text_preview: string;
  suggested_css: string;
  suggested_xpath: string;
}
