import React from 'react';
import { 
  Activity, 
  Layers, 
  Search, 
  Terminal, 
  ShieldAlert, 
  Users, 
  Plus,
  Lock,
  LogOut
} from 'lucide-react';
import { TabType, UserAccount, InjectedSelectorPayload, InspectorRequest } from './types.ts';
import { useTelemetry } from './hooks/useTelemetry.ts';
import { api } from './api/client.ts';
import { AuthModal } from './components/AuthModal.tsx';
import { OverviewDashboard } from './components/OverviewDashboard.tsx';
import { StudioFlowEditor } from './components/StudioFlowEditor.tsx';
import { DomInspectorView } from './components/DomInspectorView.tsx';
import { JobsView } from './components/JobsView.tsx';
import { DlqView } from './components/DlqView.tsx';
import { RbacView } from './components/RbacView.tsx';

export function App() {
  const [activeTab, setActiveTab] = React.useState<TabType>('overview');
  const [commandPaletteOpen, setCommandPaletteOpen] = React.useState(false);
  const [commandQuery, setCommandQuery] = React.useState('');
  const [currentUser, setCurrentUser] = React.useState<UserAccount | null>(null);
  const [authModalOpen, setAuthModalOpen] = React.useState(false);
  
  // Cross-view event communication states
  const [pendingInjection, setPendingInjection] = React.useState<InjectedSelectorPayload | null>(null);
  const [inspectorTarget, setInspectorTarget] = React.useState<InspectorRequest | null>(null);
  const [globalToast, setGlobalToast] = React.useState<string | null>(null);

  const { telemetry, history, logs } = useTelemetry();

  const showToast = React.useCallback((msg: string) => {
    setGlobalToast(msg);
    setTimeout(() => {
      setGlobalToast((curr) => (curr === msg ? null : curr));
    }, 3500);
  }, []);

  const handleNavigateToInspector = React.useCallback((req: InspectorRequest) => {
    setInspectorTarget(req);
    setActiveTab('inspector');
  }, []);

  const handleInjectToPipeline = React.useCallback((payload: InjectedSelectorPayload) => {
    setPendingInjection(payload);
    setActiveTab('studio');
    showToast(`Selector for '${payload.fieldKey}' queued for injection in Studio Flow IDE`);
  }, [showToast]);

  // Initialize Auth State by checking real session with /auth/me
  React.useEffect(() => {
    const token = api.getToken();
    if (token) {
      api.getMe()
        .then((user) => {
          setCurrentUser({
            id: user.id,
            email: user.email,
            role: user.role,
            auth_provider: 'Argon2id + JWT',
            created_at: new Date().toISOString(),
            last_active: 'Active session',
          });
        })
        .catch(() => {
          api.setToken(null);
          setCurrentUser(null);
          setAuthModalOpen(true);
        });
    } else {
      // Prompt login if unauthenticated
      setAuthModalOpen(true);
    }
  }, []);

  // Keyboard shortcut listener for Command Palette (Cmd+K / Ctrl+K)
  React.useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        setCommandPaletteOpen((prev) => !prev);
      } else if (e.key === 'Escape') {
        setCommandPaletteOpen(false);
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  const handleAuthSuccess = (user: UserAccount) => {
    setCurrentUser(user);
    setAuthModalOpen(false);
  };

  const handleLogout = () => {
    api.setToken(null);
    setCurrentUser(null);
  };

  const commandItems = [
    { label: 'Cluster Overview & Live QPS', tab: 'overview' as TabType, icon: Activity },
    { label: 'Studio Flow Visual Pipeline IDE', tab: 'studio' as TabType, icon: Layers },
    { label: 'DOM Inspector & RAG Markdown Extractor', tab: 'inspector' as TabType, icon: Search },
    { label: 'Crawl Jobs & High-Throughput Terminal', tab: 'jobs' as TabType, icon: Terminal },
    { label: 'Dead Letter Queue (DLQ) Quarantine', tab: 'dlq' as TabType, icon: ShieldAlert },
    { label: 'RBAC Security & Role Management', tab: 'rbac' as TabType, icon: Users },
  ];

  const filteredCommands = commandItems.filter((item) =>
    item.label.toLowerCase().includes(commandQuery.toLowerCase())
  );

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-[#0F172A] text-[#F8FAFC]">
      {/* Sidebar Navigation */}
      <aside className="w-64 bg-[#131B2E] border-r border-[#475569]/40 flex flex-col p-4 shrink-0 select-none">
        <div 
          onClick={() => setActiveTab('overview')}
          className="flex items-center gap-3 px-2 py-3 mb-6 border-b border-[#475569]/30 pb-4 cursor-pointer hover:opacity-90 transition-opacity"
        >
          <div className="w-8 h-8 rounded bg-[#22C55E]/10 border border-[#22C55E]/40 flex items-center justify-center text-lg">
            🦀
          </div>
          <div>
            <h1 className="font-mono text-sm font-bold text-[#22C55E] tracking-tight">Umbrust Studio</h1>
            <p className="text-[11px] text-[#94A3B8] font-mono">v0.1.0 • Control Plane</p>
          </div>
        </div>

        {/* Quick Palette Trigger */}
        <button
          onClick={() => setCommandPaletteOpen(true)}
          className="mb-4 w-full bg-[#090D16] hover:bg-[#1B2336] border border-[#475569]/40 text-[#94A3B8] hover:text-[#F8FAFC] rounded px-3 py-1.5 text-xs font-mono flex items-center justify-between transition-colors cursor-pointer"
        >
          <span className="flex items-center gap-1.5">
            <Search className="w-3.5 h-3.5" /> Quick jump...
          </span>
          <span className="text-[10px] bg-[#1E293B] px-1.5 py-0.5 rounded border border-[#475569]/40">⌘K</span>
        </button>

        <nav className="flex-1 space-y-1">
          <button
            onClick={() => setActiveTab('overview')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded text-xs font-mono font-medium transition-colors cursor-pointer ${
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
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded text-xs font-mono font-medium transition-colors cursor-pointer ${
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
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded text-xs font-mono font-medium transition-colors cursor-pointer ${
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
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded text-xs font-mono font-medium transition-colors cursor-pointer ${
              activeTab === 'jobs'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Terminal className="w-4 h-4 text-emerald-400" />
            Crawl Jobs & Logs
          </button>

          <button
            onClick={() => setActiveTab('dlq')}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded text-xs font-mono font-medium transition-colors cursor-pointer ${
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
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded text-xs font-mono font-medium transition-colors cursor-pointer ${
              activeTab === 'rbac'
                ? 'bg-[#1B2336] text-[#F8FAFC] border-l-2 border-[#22C55E]'
                : 'text-[#94A3B8] hover:bg-[#1B2336]/60 hover:text-[#F8FAFC]'
            }`}
          >
            <Users className="w-4 h-4 text-purple-400" />
            RBAC Access Control
          </button>
        </nav>

        {/* User / Session Profile Footer */}
        <div className="pt-4 border-t border-[#475569]/30">
          {currentUser ? (
            <div className="bg-[#1B2336] p-3 rounded border border-[#475569]/30 text-xs space-y-2 font-mono">
              <div className="flex items-center justify-between">
                <span className="font-bold text-[#F8FAFC] truncate max-w-[120px]">{currentUser.email}</span>
                <span className="text-[10px] bg-purple-950/60 text-purple-400 px-1.5 py-0.5 rounded border border-purple-800/40">
                  {currentUser.role}
                </span>
              </div>
              <button
                onClick={handleLogout}
                className="w-full flex items-center justify-center gap-1 py-1 text-[11px] text-[#EF4444] hover:bg-red-950/20 rounded border border-transparent hover:border-red-800/40 transition-colors cursor-pointer"
              >
                <LogOut className="w-3 h-3" /> Terminate Session
              </button>
            </div>
          ) : (
            <button
              onClick={() => setAuthModalOpen(true)}
              className="w-full flex items-center justify-center gap-2 py-2 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs font-mono transition-colors cursor-pointer"
            >
              <Lock className="w-3.5 h-3.5" /> Authenticate Operator
            </button>
          )}
        </div>
      </aside>

      {/* Main Content Area */}
      <div className="flex-1 flex flex-col overflow-hidden">
        {/* Topbar */}
        <header className="h-14 bg-[#131B2E] border-b border-[#475569]/40 flex items-center justify-between px-6 shrink-0">
          <div className="flex items-center gap-4">
            <div className="inline-flex items-center gap-2 px-3 py-1 bg-[#22C55E]/10 border border-[#22C55E]/40 rounded text-xs font-mono text-[#22C55E]">
              <span className="w-2 h-2 rounded-full bg-[#22C55E] animate-pulse"></span>
              WS TELEMETRY: {telemetry.latencyMs}ms | Region: US-East-4
            </div>
            <div className="text-xs text-[#94A3B8] font-mono hidden md:block">
              Fleet: <span className="text-[#F8FAFC]">4 Pods (16 Work-Stealing Workers)</span>
            </div>
          </div>

          <div className="flex items-center gap-3">
            <button 
              onClick={() => setActiveTab('studio')}
              className="flex items-center gap-1.5 px-3 py-1.5 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs transition-colors font-mono cursor-pointer"
            >
              <Plus className="w-3.5 h-3.5" />
              New Spider Pipeline
            </button>
          </div>
        </header>

        {/* Dynamic Tab Body with State Retention */}
        <main className="flex-1 overflow-y-auto p-6 relative">
          {globalToast && (
            <div className="fixed top-16 right-8 z-50 bg-[#1B2336] border border-[#22C55E] text-[#F8FAFC] px-4 py-2.5 rounded-md shadow-2xl text-xs font-mono flex items-center gap-2 animate-in fade-in slide-in-from-top-2">
              <span className="w-2 h-2 rounded-full bg-[#22C55E] animate-ping" />
              <span>{globalToast}</span>
            </div>
          )}

          {!currentUser ? (
            <div className="h-full flex flex-col items-center justify-center text-center p-8 space-y-4 font-mono">
              <div className="w-16 h-16 rounded-full bg-[#EF4444]/10 border border-[#EF4444]/40 text-[#EF4444] flex items-center justify-center text-2xl">
                <Lock className="w-8 h-8" />
              </div>
              <div className="space-y-1">
                <h3 className="text-base font-bold text-[#F8FAFC]">Authentication Required</h3>
                <p className="text-xs text-[#94A3B8] font-sans max-w-md">
                  Please authenticate with valid operator credentials to access cluster telemetry, spider execution controls, and DOM inspection tools.
                </p>
              </div>
              <button
                onClick={() => setAuthModalOpen(true)}
                className="px-5 py-2.5 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs transition-colors flex items-center gap-2 cursor-pointer shadow-lg"
              >
                <Lock className="w-4 h-4" /> Authenticate Operator
              </button>
            </div>
          ) : (
            <div className="h-full">
              <div className={activeTab === 'overview' ? 'h-full block' : 'hidden'}>
                <OverviewDashboard 
                  telemetry={telemetry} 
                  history={history} 
                  onNavigateTab={(tab) => setActiveTab(tab as TabType)} 
                />
              </div>

              <div className={activeTab === 'studio' ? 'h-full block' : 'hidden'}>
                <StudioFlowEditor 
                  currentUser={currentUser}
                  pendingInjection={pendingInjection}
                  onClearPendingInjection={() => setPendingInjection(null)}
                  onNavigateToInspector={handleNavigateToInspector}
                  onNavigateToJobs={() => setActiveTab('jobs')}
                />
              </div>

              <div className={activeTab === 'inspector' ? 'h-full block' : 'hidden'}>
                <DomInspectorView 
                  externalRequest={inspectorTarget}
                  onInjectSelector={handleInjectToPipeline}
                />
              </div>

              <div className={activeTab === 'jobs' ? 'h-full block' : 'hidden'}>
                <JobsView 
                  logs={logs} 
                  currentUser={currentUser}
                />
              </div>

              <div className={activeTab === 'dlq' ? 'h-full block' : 'hidden'}>
                <DlqView 
                  currentUser={currentUser}
                  onDebugInInspector={handleNavigateToInspector}
                />
              </div>

              <div className={activeTab === 'rbac' ? 'h-full block' : 'hidden'}>
                <RbacView 
                  currentUser={currentUser}
                />
              </div>
            </div>
          )}
        </main>
      </div>

      {/* Authentication Modal */}
      <AuthModal
        isOpen={authModalOpen}
        onSuccess={handleAuthSuccess}
        onClose={() => setAuthModalOpen(false)}
      />

      {/* Command Palette Modal */}
      {commandPaletteOpen && (
        <div 
          className="fixed inset-0 bg-black/70 flex items-start justify-center pt-24 p-4 z-50"
          onClick={() => setCommandPaletteOpen(false)}
        >
          <div 
            className="bg-[#1B2336] border border-[#475569] rounded-lg max-w-lg w-full overflow-hidden shadow-2xl space-y-2 p-3 font-mono"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center gap-2 px-3 py-2 bg-[#090D16] rounded border border-[#475569]/40">
              <Search className="w-4 h-4 text-[#94A3B8]" />
              <input
                type="text"
                autoFocus
                value={commandQuery}
                onChange={(e) => setCommandQuery(e.target.value)}
                placeholder="Type a command or jump to view..."
                className="flex-1 bg-transparent text-xs text-[#F8FAFC] focus:outline-none"
              />
              <span className="text-[10px] text-[#94A3B8]">ESC to close</span>
            </div>

            <div className="space-y-1">
              {filteredCommands.map((cmd) => {
                const Icon = cmd.icon;
                return (
                  <button
                    key={cmd.tab}
                    onClick={() => {
                      setActiveTab(cmd.tab);
                      setCommandPaletteOpen(false);
                      setCommandQuery('');
                    }}
                    className="w-full flex items-center justify-between px-3 py-2 rounded text-xs text-[#94A3B8] hover:bg-[#090D16] hover:text-[#F8FAFC] transition-colors cursor-pointer"
                  >
                    <span className="flex items-center gap-2">
                      <Icon className="w-4 h-4 text-[#22C55E]" />
                      {cmd.label}
                    </span>
                    <span className="text-[10px] text-[#64748B]">Jump</span>
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
