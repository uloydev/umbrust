import React from 'react';
import { 
  Activity, 
  Layers, 
  Search, 
  Terminal, 
  ShieldAlert, 
  Users, 
  Plus, 
  Play, 
  Copy, 
  Check, 
  RefreshCw,
  Clock,
  Download,
  AlertTriangle,
  UserCheck
} from 'lucide-react';
import { TabType, TelemetryState, DomNodeData } from './types.ts';
import { OverviewDashboard } from './components/OverviewDashboard.tsx';
import { StudioFlowEditor } from './components/StudioFlowEditor.tsx';

export function App() {
  const [activeTab, setActiveTab] = React.useState<TabType>('overview');
  const [telemetry] = React.useState<TelemetryState>({
    qps: 842.5,
    activeNodes: 4,
    activeTabs: 16,
    redisLag: 12,
    bloomSaturationPct: 14.8,
    healthyProxies: 48,
    quarantinedProxies: 2,
    wsConnected: true,
    latencyMs: 14,
  });

  const [targetUrl, setTargetUrl] = React.useState('https://quotes.toscrape.com');
  const [inspecting, setInspecting] = React.useState(false);
  const [inspectorResults] = React.useState<{
    title?: string;
    markdown?: string;
    nodes: DomNodeData[];
  }>({
    title: 'Quotes to Scrape',
    markdown: '# Quotes to Scrape\n\n- "The world as we have created it is a process of our thinking." — Albert Einstein\n- "It is our choices, Harry, that show what we truly are." — J.K. Rowling',
    nodes: [
      {
        tag: 'span',
        class: 'text',
        text_preview: '“The world as we have created it is a process of our thinking.”',
        suggested_css: '.quote .text',
        suggested_xpath: '//div[@class="quote"]/span[@class="text"]',
      },
      {
        tag: 'small',
        class: 'author',
        text_preview: 'Albert Einstein',
        suggested_css: '.quote .author',
        suggested_xpath: '//div[@class="quote"]//small[@class="author"]',
      },
      {
        tag: 'a',
        class: 'tag',
        text_preview: 'change, deep-thought, thinking',
        suggested_css: '.quote .tags .tag',
        suggested_xpath: '//div[@class="tags"]/a[@class="tag"]',
      },
    ],
  });

  const [copiedKey, setCopiedKey] = React.useState<string | null>(null);

  const copyToClipboard = (text: string, key: string) => {
    navigator.clipboard.writeText(text);
    setCopiedKey(key);
    setTimeout(() => setCopiedKey(null), 2000);
  };

  const handleInspect = () => {
    setInspecting(true);
    setTimeout(() => {
      setInspecting(false);
    }, 600);
  };

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-[#0F172A] text-[#F8FAFC]">
      {/* Sidebar Navigation */}
      <aside className="w-64 bg-[#131B2E] border-r border-[#475569]/40 flex flex-col p-4">
        <div className="flex items-center gap-3 px-2 py-3 mb-6">
          <div className="text-2xl">🦀</div>
          <div>
            <h1 className="font-mono text-base font-bold text-[#22C55E] tracking-tight">Umbrust Studio</h1>
            <p className="text-xs text-[#94A3B8] font-mono">Enterprise Control Plane</p>
          </div>
        </div>

        <nav className="flex-1 space-y-1">
          <button
            onClick={() => setActiveTab('overview')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-md text-sm font-medium transition-colors ${
              activeTab === 'overview'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Activity className="w-4 h-4 text-[#22C55E]" />
            Cluster Overview
          </button>

          <button
            onClick={() => setActiveTab('studio')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-md text-sm font-medium transition-colors ${
              activeTab === 'studio'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Layers className="w-4 h-4 text-blue-400" />
            Studio Flow IDE
          </button>

          <button
            onClick={() => setActiveTab('inspector')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-md text-sm font-medium transition-colors ${
              activeTab === 'inspector'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Search className="w-4 h-4 text-amber-400" />
            DOM Inspector
          </button>

          <button
            onClick={() => setActiveTab('jobs')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-md text-sm font-medium transition-colors ${
              activeTab === 'jobs'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Terminal className="w-4 h-4 text-emerald-400" />
            Crawl Jobs
          </button>

          <button
            onClick={() => setActiveTab('dlq')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-md text-sm font-medium transition-colors ${
              activeTab === 'dlq'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <ShieldAlert className="w-4 h-4 text-[#EF4444]" />
            Dead Letter Queue (2)
          </button>

          <button
            onClick={() => setActiveTab('rbac')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-md text-sm font-medium transition-colors ${
              activeTab === 'rbac'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Users className="w-4 h-4 text-purple-400" />
            RBAC Access Control
          </button>
        </nav>

        <div className="pt-4 border-t border-[#475569]/30">
          <div className="bg-[#1B2336] p-3 rounded-md border border-[#475569]/30 text-xs space-y-1">
            <div className="text-[#94A3B8]">Storage: <span className="text-[#F8FAFC] font-mono">SeaORM / SQLite</span></div>
            <div className="text-[#94A3B8]">Auth: <span className="text-[#F8FAFC] font-mono">JWT + 3-Tier RBAC</span></div>
          </div>
        </div>
      </aside>

      {/* Main View Area */}
      <div className="flex-1 flex flex-col overflow-hidden">
        {/* Topbar */}
        <header className="h-14 bg-[#131B2E] border-b border-[#475569]/40 flex items-center justify-between px-6">
          <div className="flex items-center gap-4">
            <div className="inline-flex items-center gap-2 px-3 py-1 bg-[#22C55E]/10 border border-[#22C55E]/40 rounded-full text-xs font-mono text-[#22C55E]">
              <span className="w-2 h-2 rounded-full bg-[#22C55E] animate-pulse"></span>
              WS LIVE: {telemetry.latencyMs}ms | Region: US-East-4
            </div>
            <div className="text-xs text-[#94A3B8] font-mono hidden md:block">
              Cluster: <span className="text-[#F8FAFC]">4 Pods (16 Cores)</span>
            </div>
          </div>

          <div className="flex items-center gap-3">
            <button 
              onClick={() => setActiveTab('studio')}
              className="flex items-center gap-1.5 px-3 py-1.5 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-semibold text-xs transition-colors font-mono"
            >
              <Plus className="w-3.5 h-3.5" />
              New Spider Pipeline
            </button>
          </div>
        </header>

        {/* Dynamic Tab Body */}
        <main className="flex-1 overflow-y-auto p-6">
          {activeTab === 'overview' && <OverviewDashboard telemetry={telemetry} />}
          {activeTab === 'studio' && <StudioFlowEditor />}

          {activeTab === 'inspector' && (
            <div className="space-y-6">
              <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 space-y-4">
                <h3 className="font-mono text-sm font-bold text-[#F8FAFC] flex items-center gap-2">
                  <Search className="w-4 h-4 text-amber-400" />
                  Sandboxed DOM Inspector & Visual Selector Derivation
                </h3>
                <div className="flex gap-3">
                  <input
                    type="text"
                    value={targetUrl}
                    onChange={(e) => setTargetUrl(e.target.value)}
                    className="flex-1 bg-[#090D16] border border-[#475569]/60 rounded px-3 py-2 text-sm font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
                    placeholder="https://example.com"
                  />
                  <button
                    onClick={handleInspect}
                    disabled={inspecting}
                    className="px-4 py-2 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-semibold text-xs font-mono transition-colors flex items-center gap-2"
                  >
                    {inspecting ? <RefreshCw className="w-4 h-4 animate-spin" /> : <Play className="w-4 h-4" />}
                    Inspect Page
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
                {/* Derived Selectors */}
                <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 space-y-3">
                  <h4 className="text-xs font-mono font-bold text-[#94A3B8]">INTERACTIVE ELEMENT DERIVATIONS</h4>
                  <div className="space-y-3">
                    {inspectorResults.nodes.map((node, i) => (
                      <div key={i} className="bg-[#090D16] p-3 rounded border border-[#475569]/40 space-y-2">
                        <div className="flex items-center justify-between">
                          <span className="text-xs font-mono font-bold text-amber-400">&lt;{node.tag} class="{node.class}"&gt;</span>
                          <span className="text-[10px] bg-[#1E293B] text-[#94A3B8] px-1.5 py-0.5 rounded font-mono">100% Unique Match</span>
                        </div>
                        <p className="text-xs text-[#F8FAFC] font-sans truncate">{node.text_preview}</p>
                        <div className="pt-2 border-t border-[#475569]/20 flex items-center justify-between text-xs font-mono">
                          <span className="text-[#A7F3D0]">{node.suggested_css}</span>
                          <button
                            onClick={() => copyToClipboard(node.suggested_css, `css-${i}`)}
                            className="text-[#94A3B8] hover:text-[#F8FAFC] flex items-center gap-1"
                          >
                            {copiedKey === `css-${i}` ? <Check className="w-3.5 h-3.5 text-[#22C55E]" /> : <Copy className="w-3.5 h-3.5" />}
                            Copy CSS
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>

                {/* Zero-Copy RAG Markdown Output */}
                <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 space-y-3 flex flex-col">
                  <div className="flex items-center justify-between">
                    <h4 className="text-xs font-mono font-bold text-[#94A3B8]">STREAMING RAG MARKDOWN OUTPUT (31x FASTER)</h4>
                    <button
                      onClick={() => copyToClipboard(inspectorResults.markdown || '', 'rag-md')}
                      className="text-xs text-[#22C55E] hover:underline font-mono flex items-center gap-1"
                    >
                      {copiedKey === 'rag-md' ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
                      Copy Markdown
                    </button>
                  </div>
                  <pre className="flex-1 bg-[#090D16] p-4 rounded border border-[#475569]/40 font-mono text-xs text-[#F8FAFC] overflow-y-auto whitespace-pre-wrap">
                    {inspectorResults.markdown}
                  </pre>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'jobs' && (
            <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="font-mono text-sm font-bold text-[#F8FAFC]">Active & Historical Crawl Jobs</h3>
                  <p className="text-xs text-[#94A3B8]">Tokio pipeline runs stored across Redis & SeaORM</p>
                </div>
                <button className="flex items-center gap-1.5 px-3 py-1.5 bg-[#334155] hover:bg-[#475569] text-white rounded text-xs font-mono">
                  <Download className="w-3.5 h-3.5" /> Export All Logs
                </button>
              </div>

              <table className="w-full text-left font-mono text-xs">
                <thead>
                  <tr className="border-b border-[#475569]/40 text-[#94A3B8]">
                    <th className="pb-3">SPIDER NAME</th>
                    <th className="pb-3">STATUS</th>
                    <th className="pb-3">ITEMS SCRAPED</th>
                    <th className="pb-3">ERROR RATE</th>
                    <th className="pb-3">STARTED</th>
                    <th className="pb-3">ACTIONS</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-[#475569]/20">
                  <tr>
                    <td className="py-3 font-bold text-[#F8FAFC]">Shopify Product Scraper</td>
                    <td className="py-3"><span className="px-2 py-0.5 bg-[#22C55E]/10 border border-[#22C55E]/40 text-[#22C55E] rounded">RUNNING</span></td>
                    <td className="py-3">12,450 records</td>
                    <td className="py-3 text-emerald-400">0.00%</td>
                    <td className="py-3 text-[#94A3B8] flex items-center gap-1"><Clock className="w-3 h-3" /> 12m ago</td>
                    <td className="py-3"><button className="text-amber-400 hover:underline">Pause</button></td>
                  </tr>
                  <tr>
                    <td className="py-3 font-bold text-[#F8FAFC]">Financial EDGAR Ingestor</td>
                    <td className="py-3"><span className="px-2 py-0.5 bg-blue-500/10 border border-blue-500/40 text-blue-400 rounded">COMPLETED</span></td>
                    <td className="py-3">4,800 filings</td>
                    <td className="py-3 text-emerald-400">0.00%</td>
                    <td className="py-3 text-[#94A3B8] flex items-center gap-1"><Clock className="w-3 h-3" /> 1h ago</td>
                    <td className="py-3"><button className="text-[#22C55E] hover:underline">Export JSONL</button></td>
                  </tr>
                </tbody>
              </table>
            </div>
          )}

          {activeTab === 'dlq' && (
            <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="font-mono text-sm font-bold text-[#EF4444] flex items-center gap-2">
                    <ShieldAlert className="w-4 h-4" />
                    Dead Letter Queue (DLQ) Quarantined Tasks
                  </h3>
                  <p className="text-xs text-[#94A3B8]">Tasks that exceeded retry backoff limits or encountered severe botwalls.</p>
                </div>
                <button className="px-3 py-1.5 bg-[#EF4444] text-white rounded font-bold text-xs font-mono">Purge All Quarantined</button>
              </div>

              <div className="space-y-3">
                <div className="bg-[#090D16] p-4 rounded border border-[#EF4444]/40 font-mono text-xs space-y-2">
                  <div className="flex items-center justify-between text-[#EF4444]">
                    <span className="flex items-center gap-1.5"><AlertTriangle className="w-3.5 h-3.5" /> TASK-ID: dlq-90148</span>
                    <span>ATTEMPTS: 5/5</span>
                  </div>
                  <div className="text-[#F8FAFC]">URL: https://store.example.com/restricted-catalog/sku-9941</div>
                  <div className="text-[#94A3B8] text-[11px]">Reason: Cloudflare Turnstile Verification Interception (CDP Solver Dispatched)</div>
                  <div className="pt-2 flex gap-2">
                    <button className="px-2.5 py-1 bg-[#22C55E] text-[#0F172A] rounded font-bold text-[11px]">Re-queue with Supervised Chromium</button>
                    <button className="px-2.5 py-1 bg-[#334155] text-[#F8FAFC] rounded text-[11px]">Purge Task</button>
                  </div>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'rbac' && (
            <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="font-mono text-sm font-bold text-[#F8FAFC]">Enterprise Multi-User RBAC & Audit Trails</h3>
                  <p className="text-xs text-[#94A3B8]">3-Tier security role matrix (Admin / Operator / Viewer) with OIDC SSO integration</p>
                </div>
                <button className="flex items-center gap-1.5 px-3 py-1.5 bg-[#22C55E] text-[#0F172A] rounded font-bold text-xs font-mono">
                  <UserCheck className="w-3.5 h-3.5" /> Invite Team Member
                </button>
              </div>

              <table className="w-full text-left font-mono text-xs">
                <thead>
                  <tr className="border-b border-[#475569]/40 text-[#94A3B8]">
                    <th className="pb-3">EMAIL</th>
                    <th className="pb-3">ROLE</th>
                    <th className="pb-3">AUTH PROVIDER</th>
                    <th className="pb-3">LAST ACTIVE</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-[#475569]/20">
                  <tr>
                    <td className="py-3 font-bold text-[#F8FAFC]">admin@umbrust.io</td>
                    <td className="py-3"><span className="px-2 py-0.5 bg-purple-500/10 border border-purple-500/40 text-purple-400 rounded">Admin</span></td>
                    <td className="py-3">Argon2 Password</td>
                    <td className="py-3 text-[#94A3B8]">Just now</td>
                  </tr>
                  <tr>
                    <td className="py-3 font-bold text-[#F8FAFC]">operator@enterprise.com</td>
                    <td className="py-3"><span className="px-2 py-0.5 bg-blue-500/10 border border-blue-500/40 text-blue-400 rounded">Operator</span></td>
                    <td className="py-3">Keycloak OIDC</td>
                    <td className="py-3 text-[#94A3B8]">15 mins ago</td>
                  </tr>
                  <tr>
                    <td className="py-3 font-bold text-[#F8FAFC]">analyst@firm.com</td>
                    <td className="py-3"><span className="px-2 py-0.5 bg-[#475569]/20 text-[#94A3B8] rounded">Viewer</span></td>
                    <td className="py-3">GitHub OAuth</td>
                    <td className="py-3 text-[#94A3B8]">2 hours ago</td>
                  </tr>
                </tbody>
              </table>
            </div>
          )}
        </main>
      </div>
    </div>
  );
}
