import { 
  AreaChart, 
  Area, 
  XAxis, 
  YAxis, 
  Tooltip, 
  ResponsiveContainer, 
  LineChart, 
  Line 
} from 'recharts';
import { 
  Zap, 
  Server, 
  Radio, 
  Globe, 
  CheckCircle2, 
  ArrowUpRight, 
  ShieldCheck, 
  Cpu
} from 'lucide-react';
import { TelemetryState, TelemetryHistoryPoint } from '../types.ts';

interface OverviewProps {
  telemetry: TelemetryState;
  history: TelemetryHistoryPoint[];
  onNavigateTab?: (tab: string) => void;
}

export function OverviewDashboard({ telemetry, history, onNavigateTab }: OverviewProps) {
  return (
    <div className="space-y-6">
      {/* Top Telemetry Metric Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <div 
          onClick={() => onNavigateTab?.('studio')}
          className="bg-[#1B2336] hover:border-[#22C55E]/60 transition-all cursor-pointer p-5 rounded-lg border border-[#475569]/40 relative overflow-hidden group shadow-lg"
        >
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span className="group-hover:text-[#22C55E] transition-colors">CLUSTER THROUGHPUT</span>
            <Zap className="w-4 h-4 text-[#22C55E]" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.qps} <span className="text-sm font-normal text-[#94A3B8]">req/s</span>
          </div>
          <div className="h-10 mt-3 -mx-2">
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={history}>
                <defs>
                  <linearGradient id="qpsGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#22C55E" stopOpacity={0.4}/>
                    <stop offset="95%" stopColor="#22C55E" stopOpacity={0}/>
                  </linearGradient>
                </defs>
                <Area type="monotone" dataKey="qps" stroke="#22C55E" fillOpacity={1} fill="url(#qpsGrad)" strokeWidth={2} />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div 
          onClick={() => onNavigateTab?.('jobs')}
          className="bg-[#1B2336] hover:border-blue-400/60 transition-all cursor-pointer p-5 rounded-lg border border-[#475569]/40 group shadow-lg"
        >
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span className="group-hover:text-blue-400 transition-colors">ACTIVE TOKIO WORKERS</span>
            <Server className="w-4 h-4 text-blue-400" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.activeNodes} <span className="text-sm font-normal text-[#94A3B8]">Pods (16 Threads)</span>
          </div>
          <p className="text-xs text-[#94A3B8] mt-2 font-mono flex items-center gap-1">
            <CheckCircle2 className="w-3.5 h-3.5 text-blue-400" /> RAII Watchdog: 142MB / 500MB
          </p>
        </div>

        <div 
          onClick={() => onNavigateTab?.('dlq')}
          className="bg-[#1B2336] hover:border-amber-400/60 transition-all cursor-pointer p-5 rounded-lg border border-[#475569]/40 group shadow-lg"
        >
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span className="group-hover:text-amber-400 transition-colors">REDIS STREAMS LAG</span>
            <Radio className="w-4 h-4 text-amber-400" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.redisLag} <span className="text-sm font-normal text-[#94A3B8]">tasks</span>
          </div>
          <p className="text-xs text-amber-400 mt-2 font-mono flex items-center gap-1">
            <ArrowUpRight className="w-3.5 h-3.5" /> XCLAIM Lease Timeout: 45s
          </p>
        </div>

        <div 
          onClick={() => onNavigateTab?.('inspector')}
          className="bg-[#1B2336] hover:border-purple-400/60 transition-all cursor-pointer p-5 rounded-lg border border-[#475569]/40 group shadow-lg"
        >
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span className="group-hover:text-purple-400 transition-colors">TWO-TIER BLOOM DEDUP</span>
            <Globe className="w-4 h-4 text-purple-400" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.bloomSaturationPct}%
          </div>
          <p className="text-xs text-[#94A3B8] mt-2 font-mono">
            4.2M Keys | 0.001 False-Pos Rate
          </p>
        </div>
      </div>

      {/* Main Charts & Worker Fleet Details */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Latency & QPS Multi-line chart */}
        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 lg:col-span-2 space-y-4 shadow-lg">
          <div className="flex items-center justify-between border-b border-[#475569]/30 pb-3">
            <h3 className="font-mono text-xs font-bold text-[#F8FAFC] flex items-center gap-2">
              <Cpu className="w-4 h-4 text-emerald-400" />
              REAL-TIME LATENCY & PARSING THROUGHPUT
            </h3>
            <span className="text-[11px] font-mono text-[#22C55E] bg-[#22C55E]/10 px-2 py-0.5 rounded border border-[#22C55E]/30 flex items-center gap-1">
              <span className="w-1.5 h-1.5 rounded-full bg-[#22C55E] animate-pulse"></span>
              Live Telemetry: 1s
            </span>
          </div>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart data={history}>
                <XAxis dataKey="time" stroke="#64748B" fontSize={11} fontFamily="JetBrains Mono" />
                <YAxis stroke="#64748B" fontSize={11} fontFamily="JetBrains Mono" />
                <Tooltip 
                  contentStyle={{ backgroundColor: '#090D16', borderColor: '#475569', borderRadius: '4px', fontFamily: 'JetBrains Mono', fontSize: '12px' }}
                />
                <Line type="monotone" dataKey="qps" stroke="#22C55E" strokeWidth={2} dot={{ r: 3 }} name="QPS" />
                <Line type="monotone" dataKey="rss" stroke="#38BDF8" strokeWidth={2} dot={{ r: 3 }} name="Worker RSS (MB)" />
                <Line type="monotone" dataKey="latency" stroke="#FBBF24" strokeWidth={2} dot={{ r: 3 }} name="TLS Latency (ms)" />
              </LineChart>
            </ResponsiveContainer>
          </div>
        </div>

        {/* Proxy Pool Quarantine Health */}
        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 space-y-4 shadow-lg flex flex-col justify-between">
          <div className="space-y-4">
            <div className="border-b border-[#475569]/30 pb-3 flex items-center justify-between">
              <h3 className="font-mono text-xs font-bold text-[#F8FAFC] flex items-center gap-2">
                <ShieldCheck className="w-4 h-4 text-emerald-400" />
                SMART PROXY POOL HEALTH
              </h3>
              <span className="text-[11px] font-mono text-[#22C55E]">{telemetry.healthyProxies}/{telemetry.healthyProxies + telemetry.quarantinedProxies} Healthy</span>
            </div>
            <div className="space-y-2.5">
              <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40 flex justify-between items-center text-xs font-mono">
                <span className="text-[#94A3B8]">US-East Residential (BrightData)</span>
                <span className="text-[#22C55E] font-bold">24/24 Online</span>
              </div>
              <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40 flex justify-between items-center text-xs font-mono">
                <span className="text-[#94A3B8]">EU-Central Datacenter (OxyLabs)</span>
                <span className="text-[#22C55E] font-bold">24/24 Online</span>
              </div>
              <div className="bg-[#090D16] p-3 rounded border border-[#EF4444]/40 flex justify-between items-center text-xs font-mono">
                <span className="text-[#EF4444]">AP-East Rotating Pool</span>
                <span className="text-[#EF4444] font-bold">2 Quarantined (429)</span>
              </div>
            </div>
          </div>

          <div className="pt-3 border-t border-[#475569]/30 flex justify-between items-center text-xs font-mono">
            <span className="text-[#94A3B8]">AutoThrottle EMA:</span>
            <span className="text-emerald-400 font-bold">18.4 req/slot</span>
          </div>
        </div>
      </div>
    </div>
  );
}
