import React from 'react';
import { 
  Terminal, 
  Download, 
  Pause, 
  Play, 
  Clock, 
  Search, 
  Activity,
  CheckCircle2,
  Trash2,
  ArrowDownCircle,
  Eye,
  X,
  Server
} from 'lucide-react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { SpiderRunItem, LogEntry, UserAccount } from '../types.ts';
import { api } from '../api/client.ts';

interface JobsViewProps {
  logs: LogEntry[];
  currentUser?: UserAccount | null;
}

const initialRuns: SpiderRunItem[] = [
  {
    id: 'run-shopify-902',
    spider_id: 'sp-shopify-01',
    status: 'running',
    items_scraped: 14820,
    error_rate: 0.00,
    started_at: '12m ago',
    duration: '12m 44s',
  },
  {
    id: 'run-edgar-841',
    spider_id: 'sp-edgar-02',
    status: 'completed',
    items_scraped: 4800,
    error_rate: 0.00,
    started_at: '1h ago',
    duration: '24m 10s',
  },
  {
    id: 'run-walmart-610',
    spider_id: 'sp-walmart-03',
    status: 'paused',
    items_scraped: 2319,
    error_rate: 0.04,
    started_at: '3h ago',
    duration: '45m 00s',
  },
];

export function JobsView({ logs, currentUser }: JobsViewProps) {
  const [runs, setRuns] = React.useState<SpiderRunItem[]>(initialRuns);
  const [filterLevel, setFilterLevel] = React.useState<string>('ALL');
  const [searchQuery, setSearchQuery] = React.useState<string>('');
  const [actionFeedback, setActionFeedback] = React.useState<string | null>(null);
  const [followTail, setFollowTail] = React.useState(true);
  const [clearedBeforeTimestamp, setClearedBeforeTimestamp] = React.useState<number>(0);
  const [selectedRunDetail, setSelectedRunDetail] = React.useState<SpiderRunItem | null>(null);
  const parentRef = React.useRef<HTMLDivElement>(null);

  const isViewer = currentUser?.role === 'Viewer';

  React.useEffect(() => {
    // Fetch live runs from backend storage
    api.listSpiderRuns().then((backendRuns) => {
      if (backendRuns && backendRuns.length > 0) {
        const mappedRuns: SpiderRunItem[] = backendRuns.map((r: any) => ({
          id: r.id || 'run-1',
          spider_id: r.spider_id || 'sp-active',
          status: (r.status as 'running' | 'completed' | 'paused' | 'failed') || 'completed',
          items_scraped: r.items_count !== undefined ? r.items_count : (r.items_scraped || 0),
          error_rate: r.errors_count ? (r.errors_count / Math.max(1, (r.items_count || 1))) : (r.error_rate || 0.00),
          started_at: r.started_at ? new Date(r.started_at).toLocaleTimeString() : 'Just now',
          duration: r.ended_at ? 'Completed' : 'Running',
        }));
        setRuns(mappedRuns);
      }
    }).catch(() => {});
  }, []);

  const filteredLogs = React.useMemo(() => {
    return logs.filter((log) => {
      const logTime = new Date(log.timestamp).getTime();
      if (clearedBeforeTimestamp && logTime <= clearedBeforeTimestamp) {
        return false;
      }
      const matchesLevel = filterLevel === 'ALL' || log.level === filterLevel;
      const matchesQuery = !searchQuery || 
        log.message.toLowerCase().includes(searchQuery.toLowerCase()) || 
        log.target.toLowerCase().includes(searchQuery.toLowerCase());
      return matchesLevel && matchesQuery;
    });
  }, [logs, filterLevel, searchQuery, clearedBeforeTimestamp]);

  const rowVirtualizer = useVirtualizer({
    count: filteredLogs.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 36,
    overscan: 10,
  });

  // Auto-scroll follow tail lock
  React.useEffect(() => {
    if (followTail && filteredLogs.length > 0 && parentRef.current && typeof rowVirtualizer.scrollToIndex === 'function') {
      rowVirtualizer.scrollToIndex(filteredLogs.length - 1, { align: 'end' });
    }
  }, [filteredLogs.length, followTail, rowVirtualizer]);

  const toggleRunStatus = (id: string) => {
    if (isViewer) return;
    setRuns((prev) =>
      prev.map((r) => {
        if (r.id === id) {
          const nextStatus = r.status === 'running' ? 'paused' : 'running';
          setActionFeedback(`Job ${id} status transitioned to ${nextStatus.toUpperCase()}`);
          setTimeout(() => setActionFeedback(null), 2500);
          return { ...r, status: nextStatus };
        }
        return r;
      })
    );
  };

  const handleExportFilteredLogs = () => {
    const dataStr = "data:text/json;charset=utf-8," + encodeURIComponent(
      JSON.stringify(filteredLogs, null, 2)
    );
    const downloadAnchor = document.createElement('a');
    downloadAnchor.setAttribute("href", dataStr);
    downloadAnchor.setAttribute("download", `umbrust_logs_${filterLevel.toLowerCase()}_${Date.now()}.jsonl`);
    document.body.appendChild(downloadAnchor);
    downloadAnchor.click();
    downloadAnchor.remove();
    setActionFeedback(`Exported ${filteredLogs.length} matching logs to JSONL`);
    setTimeout(() => setActionFeedback(null), 2500);
  };

  const handleClearTerminal = () => {
    setClearedBeforeTimestamp(Date.now());
    setActionFeedback('Terminal buffer cleared');
    setTimeout(() => setActionFeedback(null), 2000);
  };

  const handleExportJsonl = () => {
    const dataStr = "data:text/json;charset=utf-8," + encodeURIComponent(
      JSON.stringify(runs, null, 2)
    );
    const downloadAnchor = document.createElement('a');
    downloadAnchor.setAttribute("href", dataStr);
    downloadAnchor.setAttribute("download", `umbrust_runs_${Date.now()}.jsonl`);
    document.body.appendChild(downloadAnchor);
    downloadAnchor.click();
    downloadAnchor.remove();
    setActionFeedback('Exported all crawler runs to JSONL');
    setTimeout(() => setActionFeedback(null), 2500);
  };

  return (
    <div className="space-y-6">
      {/* Action Notification */}
      {actionFeedback && (
        <div className="bg-[#22C55E]/10 border border-[#22C55E]/40 text-[#22C55E] px-4 py-2.5 rounded-lg text-xs font-mono flex items-center gap-2">
          <CheckCircle2 className="w-4 h-4" />
          <span>{actionFeedback}</span>
        </div>
      )}

      {/* Active Pipeline Runs */}
      <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4 shadow-lg">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="font-mono text-sm font-bold text-[#F8FAFC] flex items-center gap-2">
              <Terminal className="w-4 h-4 text-emerald-400" />
              Active & Historical Pipeline Runs
            </h3>
            <p className="text-xs text-[#94A3B8] font-sans mt-0.5">
              Work-stealing execution records across Tokio cluster pods (SeaORM / SQLite)
            </p>
          </div>
          <button 
            onClick={handleExportJsonl}
            className="flex items-center gap-1.5 px-3 py-1.5 bg-[#334155] hover:bg-[#475569] text-white rounded text-xs font-mono transition-colors"
          >
            <Download className="w-3.5 h-3.5" /> Export All JSONL
          </button>
        </div>

        <div className="overflow-x-auto">
          <table className="w-full text-left font-mono text-xs">
            <thead>
              <tr className="border-b border-[#475569]/40 text-[#94A3B8]">
                <th className="pb-3">RUN ID / SPIDER</th>
                <th className="pb-3">STATUS</th>
                <th className="pb-3">ITEMS SCRAPED</th>
                <th className="pb-3">ERROR RATE</th>
                <th className="pb-3">DURATION</th>
                <th className="pb-3 text-right">ACTIONS</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#475569]/20">
              {runs.map((run) => (
                <tr 
                  key={run.id} 
                  onClick={() => setSelectedRunDetail(run)}
                  className="hover:bg-[#090D16]/60 transition-colors cursor-pointer group"
                >
                  <td className="py-3 font-bold text-[#F8FAFC]">
                    <div className="flex items-center gap-1.5 group-hover:text-blue-400 transition-colors">
                      <Eye className="w-3.5 h-3.5 opacity-0 group-hover:opacity-100 transition-opacity" />
                      <div>
                        <div>{run.spider_id}</div>
                        <div className="text-[10px] text-[#94A3B8] font-normal">{run.id}</div>
                      </div>
                    </div>
                  </td>
                  <td className="py-3">
                    {run.status === 'running' && (
                      <span className="px-2 py-0.5 bg-[#22C55E]/10 border border-[#22C55E]/40 text-[#22C55E] rounded text-[11px] font-semibold inline-flex items-center gap-1">
                        <span className="w-1.5 h-1.5 rounded-full bg-[#22C55E] animate-pulse"></span>
                        RUNNING
                      </span>
                    )}
                    {run.status === 'completed' && (
                      <span className="px-2 py-0.5 bg-blue-500/10 border border-blue-500/40 text-blue-400 rounded text-[11px]">
                        COMPLETED
                      </span>
                    )}
                    {run.status === 'paused' && (
                      <span className="px-2 py-0.5 bg-amber-500/10 border border-amber-500/40 text-amber-400 rounded text-[11px]">
                        PAUSED
                      </span>
                    )}
                  </td>
                  <td className="py-3 text-[#F8FAFC]">{run.items_scraped.toLocaleString()} records</td>
                  <td className="py-3 text-emerald-400 font-bold">{run.error_rate.toFixed(2)}%</td>
                  <td className="py-3 text-[#94A3B8]">
                    <span className="flex items-center gap-1">
                      <Clock className="w-3 h-3" /> {run.duration}
                    </span>
                  </td>
                  <td className="py-3 text-right" onClick={(e) => e.stopPropagation()}>
                    {run.status === 'running' ? (
                      <button 
                        onClick={() => toggleRunStatus(run.id)}
                        disabled={isViewer}
                        title={isViewer ? 'Operator privileges required' : undefined}
                        className={`inline-flex items-center gap-1 ${
                          isViewer ? 'text-[#64748B] opacity-50 cursor-not-allowed' : 'text-amber-400 hover:underline cursor-pointer'
                        }`}
                      >
                        <Pause className="w-3 h-3" /> Pause
                      </button>
                    ) : run.status === 'paused' ? (
                      <button 
                        onClick={() => toggleRunStatus(run.id)}
                        disabled={isViewer}
                        title={isViewer ? 'Operator privileges required' : undefined}
                        className={`inline-flex items-center gap-1 ${
                          isViewer ? 'text-[#64748B] opacity-50 cursor-not-allowed' : 'text-[#22C55E] hover:underline cursor-pointer'
                        }`}
                      >
                        <Play className="w-3 h-3" /> Resume
                      </button>
                    ) : (
                      <span className="text-[#64748B]">Archived</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {/* High-Throughput Virtualized Log Terminal */}
      <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4 flex flex-col shadow-lg">
        <div className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3">
          <div>
            <h3 className="font-mono text-sm font-bold text-[#F8FAFC] flex items-center gap-2">
              <Activity className="w-4 h-4 text-blue-400" />
              Virtualized High-Throughput Cluster Stream Terminal
            </h3>
            <p className="text-xs text-[#94A3B8] font-sans mt-0.5">
              Zero-lag virtualized rendering supporting 10,000+ line log bursts (@tanstack/react-virtual)
            </p>
          </div>

          <div className="flex items-center gap-2">
            {/* Level Filter */}
            <div className="flex bg-[#090D16] rounded border border-[#475569]/40 p-0.5 text-xs font-mono">
              {['ALL', 'INFO', 'WARN', 'ERROR'].map((lvl) => (
                <button
                  key={lvl}
                  onClick={() => setFilterLevel(lvl)}
                  className={`px-2.5 py-1 rounded transition-colors ${
                    filterLevel === lvl ? 'bg-[#1E293B] text-[#F8FAFC] font-bold' : 'text-[#94A3B8] hover:text-[#F8FAFC]'
                  }`}
                >
                  {lvl}
                </button>
              ))}
            </div>

            {/* Search */}
            <div className="relative">
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Filter logs..."
                className="bg-[#090D16] border border-[#475569]/40 rounded pl-7 pr-3 py-1 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              />
              <Search className="w-3.5 h-3.5 text-[#94A3B8] absolute left-2 top-2" />
            </div>

            {/* Terminal Actions */}
            <label className="flex items-center gap-1.5 text-xs font-mono text-[#94A3B8] bg-[#090D16] px-2 py-1 rounded border border-[#475569]/40 cursor-pointer">
              <input
                type="checkbox"
                checked={followTail}
                onChange={(e) => setFollowTail(e.target.checked)}
                className="rounded accent-[#22C55E]"
              />
              <span className="flex items-center gap-1">
                <ArrowDownCircle className="w-3 h-3 text-[#22C55E]" /> Follow Tail
              </span>
            </label>

            <button
              onClick={handleExportFilteredLogs}
              className="px-2 py-1 bg-[#090D16] hover:bg-[#1B2336] text-[#94A3B8] hover:text-[#F8FAFC] border border-[#475569]/40 rounded text-xs font-mono transition-colors flex items-center gap-1 cursor-pointer"
              title="Export filtered logs to JSONL"
            >
              <Download className="w-3 h-3 text-[#22C55E]" /> Export
            </button>

            <button
              onClick={handleClearTerminal}
              className="px-2 py-1 bg-[#090D16] hover:bg-red-950/20 text-[#94A3B8] hover:text-red-400 border border-[#475569]/40 hover:border-red-800/40 rounded text-xs font-mono transition-colors flex items-center gap-1 cursor-pointer"
              title="Clear terminal buffer"
            >
              <Trash2 className="w-3 h-3" /> Clear
            </button>
          </div>
        </div>

        {/* Virtualized Terminal Console */}
        <div
          ref={parentRef}
          className="h-80 bg-[#090D16] border border-[#475569]/40 rounded p-3 overflow-y-auto font-mono text-xs text-[#F8FAFC]"
        >
          <div
            style={{
              height: `${rowVirtualizer.getTotalSize()}px`,
              width: '100%',
              position: 'relative',
            }}
          >
            {rowVirtualizer.getVirtualItems().map((virtualRow) => {
              const log = filteredLogs[virtualRow.index];
              return (
                <div
                  key={virtualRow.key}
                  style={{
                    position: 'absolute',
                    top: 0,
                    left: 0,
                    width: '100%',
                    height: `${virtualRow.size}px`,
                    transform: `translateY(${virtualRow.start}px)`,
                  }}
                  className="flex items-center gap-3 hover:bg-[#131B2E]/60 px-2 rounded py-1 transition-colors"
                >
                  <span className="text-[#64748B] text-[11px] shrink-0">
                    {new Date(log.timestamp).toLocaleTimeString()}
                  </span>
                  <span
                    className={`px-1.5 py-0.2 rounded text-[10px] font-bold shrink-0 ${
                      log.level === 'INFO'
                        ? 'bg-blue-950/60 text-blue-400 border border-blue-800/40'
                        : log.level === 'WARN'
                        ? 'bg-amber-950/60 text-amber-400 border border-amber-800/40'
                        : 'bg-red-950/60 text-red-400 border border-red-800/40'
                    }`}
                  >
                    {log.level}
                  </span>
                  <span className="text-[#94A3B8] text-[11px] shrink-0 font-medium">
                    [{log.target}]
                  </span>
                  <span className="text-[#F8FAFC] truncate">
                    {log.message}
                  </span>
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* Run Detail Drill-Down Modal */}
      {selectedRunDetail && (
        <div 
          className="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50 backdrop-blur-sm"
          onClick={() => setSelectedRunDetail(null)}
        >
          <div 
            className="bg-[#1B2336] border border-[#475569] rounded-lg max-w-xl w-full p-6 space-y-4 shadow-2xl font-mono text-xs text-[#F8FAFC] animate-in fade-in zoom-in-95 duration-150"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between border-b border-[#475569]/40 pb-3">
              <div className="flex items-center gap-2">
                <Server className="w-4 h-4 text-blue-400" />
                <span className="font-bold text-sm">Execution Run Details ({selectedRunDetail.id})</span>
              </div>
              <button
                onClick={() => setSelectedRunDetail(null)}
                className="text-[#94A3B8] hover:text-[#F8FAFC] p-1 cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="grid grid-cols-2 gap-3">
              <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40">
                <span className="text-[#94A3B8] text-[10px] block">SPIDER TARGET</span>
                <span className="font-bold text-blue-400">{selectedRunDetail.spider_id}</span>
              </div>
              <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40">
                <span className="text-[#94A3B8] text-[10px] block">STATUS</span>
                <span className="font-bold text-[#22C55E] uppercase">{selectedRunDetail.status}</span>
              </div>
              <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40">
                <span className="text-[#94A3B8] text-[10px] block">ITEMS HARVESTED</span>
                <span className="font-bold text-emerald-400">{selectedRunDetail.items_scraped.toLocaleString()} items</span>
              </div>
              <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40">
                <span className="text-[#94A3B8] text-[10px] block">RUNTIME DURATION</span>
                <span className="font-bold text-[#F8FAFC]">{selectedRunDetail.duration}</span>
              </div>
            </div>

            <div className="p-3 bg-[#090D16] rounded border border-blue-900/40 space-y-1.5">
              <span className="text-blue-300 font-bold text-[11px] block">POD THREAD DISTRIBUTION</span>
              <div className="text-[11px] text-[#94A3B8] flex justify-between">
                <span>Tokio Workers Assigned:</span>
                <span className="text-[#F8FAFC] font-bold">16 Work-Stealing Tasks</span>
              </div>
              <div className="text-[11px] text-[#94A3B8] flex justify-between">
                <span>Pending Entry List (PEL):</span>
                <span className="text-[#22C55E] font-bold">0 Pending (Healthy)</span>
              </div>
            </div>

            <div className="flex justify-end pt-2 border-t border-[#475569]/40">
              <button
                onClick={() => setSelectedRunDetail(null)}
                className="px-4 py-1.5 bg-[#334155] hover:bg-[#475569] text-[#F8FAFC] rounded text-xs cursor-pointer font-bold"
              >
                Close
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
