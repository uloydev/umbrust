import React from 'react';
import { 
  ShieldAlert, 
  AlertTriangle, 
  RefreshCw, 
  Trash2, 
  Check, 
  Bot,
  Search,
  FileCode2,
  ChevronDown,
  ChevronUp
} from 'lucide-react';
import { DLQTask, InspectorRequest, UserAccount } from '../types.ts';

interface DlqViewProps {
  currentUser?: UserAccount | null;
  onDebugInInspector?: (req: InspectorRequest) => void;
}

const initialDlqTasks: DLQTask[] = [
  {
    id: 'dlq-1',
    task_id: 'task-dlq-90148',
    url: 'https://store.example.com/restricted-catalog/sku-9941',
    spider_id: 'sp-shopify-01',
    attempts: 5,
    max_attempts: 5,
    reason: 'Cloudflare Turnstile Verification Interception (CDP Solver Required)',
    quarantined_at: '14m ago',
    payload_json: '{\n  "sku": "sku-9941",\n  "category": "apparel",\n  "proxy_exit": "AP-East"\n}',
  },
  {
    id: 'dlq-2',
    task_id: 'task-dlq-90152',
    url: 'https://securities.firm.internal/filings/doc-8120',
    spider_id: 'sp-edgar-02',
    attempts: 5,
    max_attempts: 5,
    reason: 'HTTP 429 Too Many Requests (Rate Limit Quota Exceeded on Provider OxyLabs)',
    quarantined_at: '32m ago',
    payload_json: '{\n  "filing_type": "10-K",\n  "year": 2025\n}',
  },
  {
    id: 'dlq-3',
    task_id: 'task-dlq-90159',
    url: 'https://store.example.com/item/out-of-stock-probe',
    spider_id: 'sp-shopify-01',
    attempts: 3,
    max_attempts: 5,
    reason: 'Schema contract invariant violated: Relocated node matched with similarity 0.82 but failed schema validation: Price is out of acceptable bounds (price <= 0.00)',
    quarantined_at: '5m ago',
    payload_json: '{\n  "title": "Industrial CNC Mill Probe",\n  "price": 0.00,\n  "sku": "PRB-001",\n  "stock_status": "Out of Stock"\n}',
  },
];

export function DlqView({ currentUser, onDebugInInspector }: DlqViewProps) {
  const [tasks, setTasks] = React.useState<DLQTask[]>(initialDlqTasks);
  const [selectedTaskIds, setSelectedTaskIds] = React.useState<string[]>([]);
  const [searchFilter, setSearchFilter] = React.useState('');
  const [requeuingId, setRequeuingId] = React.useState<string | null>(null);
  const [purgedMessage, setPurgedMessage] = React.useState<string | null>(null);
  const [expandedDiffTaskId, setExpandedDiffTaskId] = React.useState<string | null>(null);

  const isViewer = currentUser?.role === 'Viewer';

  const filteredTasks = React.useMemo(() => {
    if (!searchFilter.trim()) return tasks;
    const q = searchFilter.toLowerCase();
    return tasks.filter(
      (t) =>
        t.task_id.toLowerCase().includes(q) ||
        t.url.toLowerCase().includes(q) ||
        t.reason.toLowerCase().includes(q) ||
        t.spider_id.toLowerCase().includes(q)
    );
  }, [tasks, searchFilter]);

  const handleSelectAll = (checked: boolean) => {
    if (checked) {
      setSelectedTaskIds(filteredTasks.map((t) => t.id));
    } else {
      setSelectedTaskIds([]);
    }
  };

  const handleToggleSelect = (id: string) => {
    setSelectedTaskIds((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id]
    );
  };

  const handleBulkRequeue = () => {
    if (isViewer || selectedTaskIds.length === 0) return;
    const count = selectedTaskIds.length;
    setTasks((prev) => prev.filter((t) => !selectedTaskIds.includes(t.id)));
    setSelectedTaskIds([]);
    setPurgedMessage(`Re-queued ${count} selected tasks with Supervised CDP Solver.`);
    setTimeout(() => setPurgedMessage(null), 3000);
  };

  const handleBulkPurge = () => {
    if (isViewer || selectedTaskIds.length === 0) return;
    const count = selectedTaskIds.length;
    setTasks((prev) => prev.filter((t) => !selectedTaskIds.includes(t.id)));
    setSelectedTaskIds([]);
    setPurgedMessage(`Purged ${count} selected tasks from Pending Entry List.`);
    setTimeout(() => setPurgedMessage(null), 3000);
  };

  const handleRequeue = (id: string) => {
    if (isViewer) return;
    setRequeuingId(id);
    setTimeout(() => {
      setTasks((prev) => prev.filter((t) => t.id !== id));
      setRequeuingId(null);
      setPurgedMessage(`Task ${id} re-queued with Supervised CDP Chromium Solver.`);
      setTimeout(() => setPurgedMessage(null), 3000);
    }, 600);
  };

  const handlePurge = (id: string) => {
    if (isViewer) return;
    setTasks((prev) => prev.filter((t) => t.id !== id));
  };

  const handlePurgeAll = () => {
    if (isViewer) return;
    setTasks([]);
    setPurgedMessage('All quarantined DLQ tasks purged from Redis Pending Entry List.');
    setTimeout(() => setPurgedMessage(null), 3000);
  };

  return (
    <div className="space-y-6">
      {/* Header & Overview */}
      <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div>
            <h3 className="font-mono text-sm font-bold text-[#EF4444] flex items-center gap-2">
              <ShieldAlert className="w-4 h-4" />
              Dead Letter Queue (DLQ) Quarantined Task Supervision
            </h3>
            <p className="text-xs text-[#94A3B8] font-sans mt-0.5">
              Tasks exceeding retry backoff budgets or intercepted by anti-bot walls stored in <code className="text-[#F8FAFC] font-mono">umbrust:jobs:dlq</code>
            </p>
          </div>

          <div className="flex items-center gap-2">
            {selectedTaskIds.length > 0 && (
              <>
                <button
                  onClick={handleBulkRequeue}
                  disabled={isViewer}
                  title={isViewer ? 'Operator privileges required' : undefined}
                  className={`px-3 py-1.5 rounded font-bold text-xs font-mono transition-colors flex items-center gap-1.5 ${
                    isViewer
                      ? 'bg-[#1E293B] text-[#94A3B8] opacity-50 cursor-not-allowed border border-[#475569]/30'
                      : 'bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] cursor-pointer'
                  }`}
                >
                  <Bot className="w-3.5 h-3.5" /> Re-queue Selected ({selectedTaskIds.length})
                </button>
                <button
                  onClick={handleBulkPurge}
                  disabled={isViewer}
                  title={isViewer ? 'Admin privileges required' : undefined}
                  className={`px-3 py-1.5 rounded font-bold text-xs font-mono transition-colors flex items-center gap-1.5 ${
                    isViewer
                      ? 'bg-[#1E293B] text-[#94A3B8] opacity-50 cursor-not-allowed border border-[#475569]/30'
                      : 'bg-red-950/60 hover:bg-red-900/80 text-red-300 border border-red-800/60 cursor-pointer'
                  }`}
                >
                  <Trash2 className="w-3.5 h-3.5" /> Purge Selected ({selectedTaskIds.length})
                </button>
              </>
            )}

            {tasks.length > 0 && (
              <button
                onClick={handlePurgeAll}
                disabled={isViewer}
                title={isViewer ? 'Admin privileges required to purge DLQ' : undefined}
                className={`px-3.5 py-1.5 rounded font-bold text-xs font-mono transition-colors flex items-center gap-1.5 ${
                  isViewer
                    ? 'bg-[#1E293B] text-[#94A3B8] opacity-50 cursor-not-allowed border border-[#475569]/30'
                    : 'bg-[#EF4444] hover:bg-[#EF4444]/90 text-white cursor-pointer'
                }`}
              >
                <Trash2 className="w-3.5 h-3.5" /> Purge All ({tasks.length})
              </button>
            )}
          </div>
        </div>

        {/* Filter & Bulk Select Toolbar */}
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pt-2 border-t border-[#475569]/30 text-xs font-mono">
          <label className="flex items-center gap-2 cursor-pointer text-[#94A3B8] hover:text-[#F8FAFC]">
            <input
              type="checkbox"
              checked={selectedTaskIds.length > 0 && selectedTaskIds.length === filteredTasks.length}
              onChange={(e) => handleSelectAll(e.target.checked)}
              className="accent-[#22C55E] rounded"
            />
            <span>Select All ({filteredTasks.length} visible)</span>
          </label>

          <div className="relative">
            <input
              type="text"
              value={searchFilter}
              onChange={(e) => setSearchFilter(e.target.value)}
              placeholder="Search by URL, error reason, or spider..."
              className="bg-[#090D16] border border-[#475569]/60 rounded pl-7 pr-3 py-1 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E] w-64"
            />
            <Search className="w-3.5 h-3.5 text-[#94A3B8] absolute left-2 top-2" />
          </div>
        </div>

        {purgedMessage && (
          <div className="bg-[#22C55E]/10 border border-[#22C55E]/40 text-[#22C55E] px-4 py-2 rounded text-xs font-mono flex items-center gap-2">
            <Check className="w-4 h-4" />
            <span>{purgedMessage}</span>
          </div>
        )}
      </div>

      {/* Task Cards */}
      {tasks.length === 0 ? (
        <div className="bg-[#1B2336] p-12 rounded-lg border border-[#475569]/40 text-center space-y-3">
          <div className="w-12 h-12 rounded-full bg-[#22C55E]/10 text-[#22C55E] flex items-center justify-center mx-auto">
            <Check className="w-6 h-6" />
          </div>
          <h4 className="font-mono text-sm font-bold text-[#F8FAFC]">DLQ is Empty</h4>
          <p className="text-xs text-[#94A3B8] max-w-md mx-auto">
            Zero tasks are currently quarantined. All distributed Tokio crawler workers are operating within nominal retry thresholds.
          </p>
        </div>
      ) : (
        <div className="space-y-4">
          {filteredTasks.map((task) => {
            const isSchemaFailure = task.reason.toLowerCase().includes('schema');
            const isDiffOpen = expandedDiffTaskId === task.id;
            const isSelected = selectedTaskIds.includes(task.id);

            return (
              <div
                key={task.id}
                className={`p-5 rounded-lg border font-mono text-xs space-y-3 shadow-lg transition-all ${
                  isSelected
                    ? 'bg-[#090D16] border-[#22C55E] ring-1 ring-[#22C55E]/40'
                    : 'bg-[#090D16] border-[#EF4444]/40'
                }`}
              >
                <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-[#475569]/30 pb-3">
                  <div className="flex items-center gap-2 text-[#EF4444] font-bold">
                    <input
                      type="checkbox"
                      checked={isSelected}
                      onChange={() => handleToggleSelect(task.id)}
                      className="accent-[#22C55E] rounded mr-1 cursor-pointer"
                    />
                    <AlertTriangle className="w-4 h-4" />
                    <span>{task.task_id}</span>
                    <span className="text-[10px] bg-[#EF4444]/10 text-[#EF4444] px-2 py-0.5 rounded border border-[#EF4444]/30">
                      ATTEMPTS: {task.attempts}/{task.max_attempts}
                    </span>
                    {isSchemaFailure && (
                      <span className="text-[10px] bg-purple-950/60 text-purple-400 px-2 py-0.5 rounded border border-purple-800/40">
                        0% Silent Poisoning Protected
                      </span>
                    )}
                  </div>
                  <div className="text-[11px] text-[#94A3B8]">
                    Spider: <strong className="text-[#F8FAFC]">{task.spider_id}</strong> | Quarantined: {task.quarantined_at}
                  </div>
                </div>

                <div>
                  <span className="text-[#94A3B8] text-[11px]">TARGET URL:</span>
                  <div className="text-[#F8FAFC] font-bold break-all">{task.url}</div>
                </div>

                <div>
                  <span className="text-[#94A3B8] text-[11px]">INTERCEPTION / FAILURE REASON:</span>
                  <div className="text-amber-300 bg-amber-950/30 p-2 rounded border border-amber-800/40 text-[11px] mt-1">
                    {task.reason}
                  </div>
                </div>

                {/* Schema Contract Side-by-Side Diff Viewer */}
                {isSchemaFailure && (
                  <div>
                    <button
                      onClick={() => setExpandedDiffTaskId(isDiffOpen ? null : task.id)}
                      className="text-[11px] text-purple-400 hover:text-purple-300 flex items-center gap-1.5 cursor-pointer py-1 font-bold"
                    >
                      <FileCode2 className="w-3.5 h-3.5" />
                      {isDiffOpen ? 'Hide Schema Contract Violation Diff' : 'Inspect Schema Contract Violation Diff (0% Poisoning)'}
                      {isDiffOpen ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
                    </button>

                    {isDiffOpen && (
                      <div className="mt-2 grid grid-cols-1 md:grid-cols-2 gap-3 p-3 bg-[#131B2E] border border-purple-800/50 rounded-lg animate-in fade-in duration-150">
                        <div className="space-y-1">
                          <div className="text-[11px] text-emerald-400 font-bold flex items-center justify-between">
                            <span>EXPECTED SCHEMA CONTRACT</span>
                            <span className="text-[10px] bg-emerald-950/60 px-1.5 py-0.2 rounded border border-emerald-800/40">validator</span>
                          </div>
                          <pre className="p-2 bg-[#090D16] rounded border border-[#475569]/30 text-[11px] text-emerald-300 overflow-x-auto">
{`struct ProductRecord {
  title: String (min_length: 1),
  price: f64 [0.01 .. 100000.00], // FAILED: received 0.00
  sku: String [data-sku],
}`}
                          </pre>
                        </div>

                        <div className="space-y-1">
                          <div className="text-[11px] text-[#EF4444] font-bold flex items-center justify-between">
                            <span>EXTRACTED CANDIDATE PAYLOAD</span>
                            <span className="text-[10px] bg-red-950/60 px-1.5 py-0.2 rounded border border-red-800/40">Rejected</span>
                          </div>
                          <pre className="p-2 bg-[#090D16] rounded border border-red-800/50 text-[11px] text-red-300 overflow-x-auto">
{task.payload_json || '{\n  "price": 0.00\n}'}
                          </pre>
                        </div>
                      </div>
                    )}
                  </div>
                )}

                {task.payload_json && !isDiffOpen && (
                  <div>
                    <span className="text-[#94A3B8] text-[11px]">SAVED TASK CONTEXT (JSON):</span>
                    <pre className="bg-[#131B2E] p-2.5 rounded border border-[#475569]/30 text-[11px] text-[#F8FAFC] overflow-x-auto mt-1">
                      {task.payload_json}
                    </pre>
                  </div>
                )}

                <div className="pt-2 flex flex-wrap gap-2 justify-end border-t border-[#475569]/30">
                  {onDebugInInspector && (
                    <button
                      onClick={() =>
                        onDebugInInspector({
                          url: task.url,
                          profile: 'chrome',
                          autoRun: true,
                        })
                      }
                      className="px-3 py-1.5 bg-[#1B2336] hover:bg-[#272F42] text-amber-400 border border-amber-500/40 rounded font-bold text-xs font-mono transition-colors flex items-center gap-1.5 cursor-pointer"
                      title="Load this quarantined URL directly into DOM Inspector"
                    >
                      <Search className="w-3.5 h-3.5 text-amber-400" />
                      Debug in Inspector
                    </button>
                  )}

                  <button
                    onClick={() => handleRequeue(task.id)}
                    disabled={requeuingId === task.id || isViewer}
                    title={isViewer ? 'Operator or Admin privileges required to re-queue tasks' : undefined}
                    className={`px-3 py-1.5 rounded font-bold text-xs font-mono transition-colors flex items-center gap-1.5 ${
                      isViewer
                        ? 'bg-[#1E293B] text-[#94A3B8] opacity-50 cursor-not-allowed border border-[#475569]/30'
                        : 'bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] cursor-pointer disabled:opacity-50'
                    }`}
                  >
                    {requeuingId === task.id ? (
                      <RefreshCw className="w-3.5 h-3.5 animate-spin" />
                    ) : (
                      <Bot className="w-3.5 h-3.5" />
                    )}
                    Re-queue with Supervised CDP Solver
                  </button>
                  <button
                    onClick={() => handlePurge(task.id)}
                    disabled={isViewer}
                    title={isViewer ? 'Operator or Admin privileges required to purge tasks' : undefined}
                    className={`px-3 py-1.5 rounded text-xs font-mono transition-colors flex items-center gap-1 ${
                      isViewer
                        ? 'bg-[#1E293B] text-[#94A3B8] opacity-50 cursor-not-allowed border border-[#475569]/30'
                        : 'bg-[#334155] hover:bg-[#475569] text-[#F8FAFC] cursor-pointer'
                    }`}
                  >
                    <Trash2 className="w-3.5 h-3.5 text-red-400" /> Purge
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
