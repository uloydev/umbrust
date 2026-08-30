import { X, Sliders } from 'lucide-react';
import { ParsedSpiderConfig } from '../utils/astSync.ts';

interface NodePropertiesDrawerProps {
  isOpen: boolean;
  onClose: () => void;
  selectedNodeId: string | null;
  config: ParsedSpiderConfig;
  onChangeConfig: (newConfig: ParsedSpiderConfig) => void;
  disabled?: boolean;
}

export function NodePropertiesDrawer({
  isOpen,
  onClose,
  selectedNodeId,
  config,
  onChangeConfig,
  disabled,
}: NodePropertiesDrawerProps) {
  if (!isOpen || !selectedNodeId) return null;

  const isSource = selectedNodeId === 'node-source' || selectedNodeId === '1';
  const isFetcher = selectedNodeId === 'node-fetcher' || selectedNodeId === '2';
  const isParser = selectedNodeId === 'node-parser' || selectedNodeId.startsWith('parser') || selectedNodeId === '3';
  const isGuard = selectedNodeId === 'node-guard' || selectedNodeId === '4';
  const isCdp = selectedNodeId === 'node-cdp' || selectedNodeId.startsWith('cdp');
  const isSink = selectedNodeId === 'node-sink' || selectedNodeId === '5';

  return (
    <div className="absolute right-4 top-16 bottom-4 w-96 bg-[#131B2E] border border-[#475569]/60 rounded-lg shadow-2xl z-30 flex flex-col overflow-hidden font-mono text-xs animate-in slide-in-from-right-4 duration-200">
      {/* Header */}
      <div className="px-4 py-3 bg-[#1B2336] border-b border-[#475569]/40 flex items-center justify-between">
        <div className="flex items-center gap-2 text-[#F8FAFC]">
          <Sliders className="w-4 h-4 text-[#22C55E]" />
          <span className="font-bold">
            {isSource ? 'Source & Scheduling Properties' :
             isFetcher ? 'Transport & TLS Profile' :
             isParser ? 'Zero-Copy Parser Rules' :
             isGuard ? 'Schema Invariant Contract' :
             isCdp ? 'CDP Turnstile Automation' :
             isSink ? 'Export Stream Sink' : 'Node Properties'}
          </span>
        </div>
        <button
          onClick={onClose}
          className="text-[#94A3B8] hover:text-[#F8FAFC] p-1 cursor-pointer transition-colors"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      {/* Body */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4 text-[#F8FAFC]">
        {isSource && (
          <div className="space-y-3">
            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">SPIDER NAME</label>
              <input
                type="text"
                disabled={disabled}
                value={config.spider_name || ''}
                onChange={(e) => onChangeConfig({ ...config, spider_name: e.target.value })}
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              />
            </div>

            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">CONCURRENCY (WORK-STEALING TASKS)</label>
              <input
                type="number"
                disabled={disabled}
                min={1}
                max={128}
                value={config.concurrency || 16}
                onChange={(e) => onChangeConfig({ ...config, concurrency: parseInt(e.target.value, 10) || 16 })}
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              />
            </div>

            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">START URL</label>
              <input
                type="text"
                disabled={disabled}
                value={config.start_urls?.[0] || ''}
                onChange={(e) => onChangeConfig({ ...config, start_urls: [e.target.value] })}
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              />
            </div>
          </div>
        )}

        {isFetcher && (
          <div className="space-y-3">
            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">TLS FINGERPRINT PROFILE (JA4 / BORINGSSL)</label>
              <select
                disabled={disabled}
                value={config.tls_profile || 'chrome_128'}
                onChange={(e) => onChangeConfig({ ...config, tls_profile: e.target.value })}
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              >
                <option value="chrome_128">Chrome 128 (Windows/macOS JA4)</option>
                <option value="firefox_124">Firefox 124 (Strict SNI/ALPN)</option>
                <option value="safari_17">Safari 17 (Apple Silicon Profile)</option>
              </select>
            </div>

            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">ENCRYPTED DOH RESOLVER</label>
              <select
                disabled={disabled}
                value={config.doh_resolver || 'cloudflare'}
                onChange={(e) => onChangeConfig({ ...config, doh_resolver: e.target.value })}
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              >
                <option value="cloudflare">Cloudflare DoH (1.1.1.1)</option>
                <option value="google">Google DoH (8.8.8.8)</option>
                <option value="quad9">Quad9 Secure DoH</option>
              </select>
            </div>

            <label className="flex items-center gap-2 text-xs cursor-pointer pt-1">
              <input
                type="checkbox"
                disabled={disabled}
                checked={config.impersonate_http2 !== false}
                onChange={(e) => onChangeConfig({ ...config, impersonate_http2: e.target.checked })}
                className="accent-[#22C55E] rounded"
              />
              <span className="text-[#94A3B8]">Impersonate HTTP/2 Frame Sequence & Window Settings</span>
            </label>
          </div>
        )}

        {isParser && (
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <span className="text-[#94A3B8] text-[11px]">ACTIVE SELECTORS</span>
              <button
                disabled={disabled}
                onClick={() => {
                  const key = prompt('Field name (e.g. sku, price):', 'field_key') || 'field_key';
                  const sel = prompt(`CSS Selector for ${key}:`, '.item') || '.item';
                  onChangeConfig({
                    ...config,
                    selectors: { ...(config.selectors || {}), [key]: sel },
                  });
                }}
                className="text-[10px] text-[#22C55E] hover:underline cursor-pointer"
              >
                + Add Field
              </button>
            </div>

            {Object.entries(config.selectors || {}).map(([k, v]) => (
              <div key={k} className="bg-[#090D16] p-2 rounded border border-[#475569]/40 space-y-1">
                <div className="flex justify-between text-[11px] text-amber-400 font-bold">
                  <span>{k}</span>
                  <button
                    disabled={disabled}
                    onClick={() => {
                      const newSels = { ...config.selectors };
                      delete newSels[k];
                      onChangeConfig({ ...config, selectors: newSels });
                    }}
                    className="text-red-400 hover:text-red-300 text-[10px] cursor-pointer"
                  >
                    Remove
                  </button>
                </div>
                <input
                  type="text"
                  disabled={disabled}
                  value={v}
                  onChange={(e) =>
                    onChangeConfig({
                      ...config,
                      selectors: { ...(config.selectors || {}), [k]: e.target.value },
                    })
                  }
                  className="w-full bg-[#131B2E] border border-[#475569]/40 rounded px-2 py-1 text-[11px] text-[#F8FAFC]"
                />
              </div>
            ))}
          </div>
        )}

        {isGuard && (
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <span className="text-[#94A3B8] text-[11px]">TYPED SCHEMA GUARDS</span>
              <button
                disabled={disabled}
                onClick={() => {
                  const field = prompt('Guard field name:', 'price') || 'price';
                  onChangeConfig({
                    ...config,
                    schema_guard: {
                      ...(config.schema_guard || {}),
                      [field]: { type: 'f64', min: 0.01, max: 100000 },
                    },
                  });
                }}
                className="text-[10px] text-purple-400 hover:underline cursor-pointer"
              >
                + Add Guard
              </button>
            </div>

            {Object.entries(config.schema_guard || {}).map(([field, rule]) => (
              <div key={field} className="bg-[#090D16] p-2.5 rounded border border-purple-800/40 space-y-2">
                <div className="flex justify-between text-[11px] text-purple-300 font-bold">
                  <span>{field}</span>
                  <button
                    disabled={disabled}
                    onClick={() => {
                      const newGuards = { ...config.schema_guard };
                      delete newGuards[field];
                      onChangeConfig({ ...config, schema_guard: newGuards });
                    }}
                    className="text-red-400 hover:text-red-300 text-[10px] cursor-pointer"
                  >
                    Remove
                  </button>
                </div>

                <div className="grid grid-cols-2 gap-2 text-[11px]">
                  <div>
                    <span className="text-[#94A3B8] text-[10px] block">TYPE</span>
                    <select
                      disabled={disabled}
                      value={rule.type || 'string'}
                      onChange={(e) => {
                        const next = { ...config.schema_guard, [field]: { ...rule, type: e.target.value } };
                        onChangeConfig({ ...config, schema_guard: next });
                      }}
                      className="w-full bg-[#131B2E] border border-[#475569]/40 rounded px-1.5 py-1 text-[11px] text-[#F8FAFC]"
                    >
                      <option value="string">string</option>
                      <option value="f64">f64 (numeric)</option>
                    </select>
                  </div>

                  <div>
                    <span className="text-[#94A3B8] text-[10px] block">MIN VALUE / LEN</span>
                    <input
                      type="number"
                      disabled={disabled}
                      value={rule.min !== undefined ? rule.min : (rule.min_length || '')}
                      onChange={(e) => {
                        const val = parseFloat(e.target.value);
                        const next = { ...config.schema_guard, [field]: { ...rule, min: val, min_length: parseInt(e.target.value, 10) } };
                        onChangeConfig({ ...config, schema_guard: next });
                      }}
                      className="w-full bg-[#131B2E] border border-[#475569]/40 rounded px-1.5 py-1 text-[11px] text-[#F8FAFC]"
                    />
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}

        {isCdp && (
          <div className="space-y-3">
            <label className="flex items-center gap-2 text-xs cursor-pointer">
              <input
                type="checkbox"
                disabled={disabled}
                checked={config.anti_bot?.cdp_turnstile_solver || false}
                onChange={(e) =>
                  onChangeConfig({
                    ...config,
                    anti_bot: { ...(config.anti_bot || {}), cdp_turnstile_solver: e.target.checked },
                  })
                }
                className="accent-pink-500 rounded"
              />
              <span className="text-pink-300 font-bold">Enable Supervised Turnstile Solver</span>
            </label>

            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">QUARANTINE BACKOFF (SECONDS)</label>
              <input
                type="number"
                disabled={disabled}
                value={config.anti_bot?.quarantine_backoff_secs || 45}
                onChange={(e) =>
                  onChangeConfig({
                    ...config,
                    anti_bot: { ...(config.anti_bot || {}), quarantine_backoff_secs: parseInt(e.target.value, 10) || 45 },
                  })
                }
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC]"
              />
            </div>
          </div>
        )}

        {isSink && (
          <div className="space-y-3">
            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">EXPORT FORMAT</label>
              <select
                disabled={disabled}
                value={config.export?.format || 'jsonl'}
                onChange={(e) =>
                  onChangeConfig({
                    ...config,
                    export: { ...(config.export || {}), format: e.target.value },
                  })
                }
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC]"
              >
                <option value="jsonl">JSONL (Streaming)</option>
                <option value="parquet">Parquet (Columnar / S3)</option>
                <option value="csv">CSV (Standard)</option>
              </select>
            </div>

            <div>
              <label className="text-[#94A3B8] text-[11px] block mb-1">SINK URI TARGET</label>
              <input
                type="text"
                disabled={disabled}
                value={config.export?.sink || ''}
                onChange={(e) =>
                  onChangeConfig({
                    ...config,
                    export: { ...(config.export || {}), sink: e.target.value },
                  })
                }
                className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-2.5 py-1.5 text-xs text-[#F8FAFC]"
              />
            </div>
          </div>
        )}
      </div>

      <div className="p-3 bg-[#1B2336] border-t border-[#475569]/40 flex justify-end">
        <button
          onClick={onClose}
          className="px-3 py-1 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs cursor-pointer transition-colors"
        >
          Apply Changes
        </button>
      </div>
    </div>
  );
}
