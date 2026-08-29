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
import { Zap, Server, Radio, Globe, CheckCircle2, ArrowUpRight } from 'lucide-react';
import { TelemetryState } from '../types.ts';

const telemetryHistory = [
  { time: '03:50', qps: 780, rss: 135, lag: 15 },
  { time: '03:51', qps: 810, rss: 138, lag: 14 },
  { time: '03:52', qps: 795, rss: 140, lag: 12 },
  { time: '03:53', qps: 840, rss: 142, lag: 10 },
  { time: '03:54', qps: 860, rss: 141, lag: 11 },
  { time: '03:55', qps: 842, rss: 142, lag: 12 },
];

export function OverviewDashboard({ telemetry }: { telemetry: TelemetryState }) {
  return (
    <div className="space-y-6">
      {/* Top Telemetry Metric Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 relative overflow-hidden">
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span>CLUSTER THROUGHPUT</span>
            <Zap className="w-4 h-4 text-[#22C55E]" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.qps} <span className="text-sm font-normal text-[#94A3B8]">req/s</span>
          </div>
          <div className="h-10 mt-3 -mx-2">
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={telemetryHistory}>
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

        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40">
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span>ACTIVE K8S WORKERS</span>
            <Server className="w-4 h-4 text-blue-400" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.activeNodes} <span className="text-sm font-normal text-[#94A3B8]">Pods (16 Tabs)</span>
          </div>
          <p className="text-xs text-[#94A3B8] mt-2 font-mono flex items-center gap-1">
            <CheckCircle2 className="w-3.5 h-3.5 text-blue-400" /> RAII Watchdog: 142MB / 500MB
          </p>
        </div>

        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40">
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span>REDIS STREAMS LAG</span>
            <Radio className="w-4 h-4 text-amber-400" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.redisLag} <span className="text-sm font-normal text-[#94A3B8]">tasks</span>
          </div>
          <p className="text-xs text-amber-400 mt-2 font-mono flex items-center gap-1">
            <ArrowUpRight className="w-3.5 h-3.5" /> XCLAIM Lease Timeout: 45s
          </p>
        </div>

        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40">
          <div className="flex items-center justify-between text-[#94A3B8] text-xs font-mono mb-2">
            <span>TWO-TIER BLOOM DEDUP</span>
            <Globe className="w-4 h-4 text-purple-400" />
          </div>
          <div className="text-3xl font-bold font-mono text-[#F8FAFC]">
            {telemetry.bloomSaturationPct}%
          </div>
          <p className="text-xs text-[#94A3B8] mt-2 font-mono">
            4.2M Keys | 0.001 False-Pos
          </p>
        </div>
      </div>

      {/* Main Charts & Worker Fleet Details */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Latency & QPS Multi-line chart */}
        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 lg:col-span-2 space-y-4">
          <div className="flex items-center justify-between border-b border-[#475569]/30 pb-3">
            <h3 className="font-mono text-xs font-bold text-[#F8FAFC]">REAL-TIME LATENCY & PARSING THROUGHPUT</h3>
            <span className="text-[11px] font-mono text-[#22C55E] bg-[#22C55E]/10 px-2 py-0.5 rounded border border-[#22C55E]/30">Live Polling: 1s</span>
          </div>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart data={telemetryHistory}>
                <XAxis dataKey="time" stroke="#64748B" fontSize={11} fontFamily="JetBrains Mono" />
                <YAxis stroke="#64748B" fontSize={11} fontFamily="JetBrains Mono" />
                <Tooltip 
                  contentStyle={{ backgroundColor: '#090D16', borderColor: '#475569', borderRadius: '4px', fontFamily: 'JetBrains Mono', fontSize: '12px' }}
                />
                <Line type="monotone" dataKey="qps" stroke="#22C55E" strokeWidth={2} dot={{ r: 3 }} name="QPS" />
                <Line type="monotone" dataKey="rss" stroke="#38BDF8" strokeWidth={2} dot={{ r: 3 }} name="Worker RSS (MB)" />
              </LineChart>
            </ResponsiveContainer>
          </div>
        </div>

        {/* Proxy Pool Quarantine Health */}
        <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 space-y-4">
          <div className="border-b border-[#475569]/30 pb-3">
            <h3 className="font-mono text-xs font-bold text-[#F8FAFC]">SMART PROXY POOL HEALTH</h3>
          </div>
          <div className="space-y-3">
            <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40 flex justify-between items-center">
              <span className="text-xs font-mono text-[#94A3B8]">US-East Residential (BrightData)</span>
              <span className="text-xs font-mono text-[#22C55E] font-bold">24/24 Online</span>
            </div>
            <div className="bg-[#090D16] p-3 rounded border border-[#475569]/40 flex justify-between items-center">
              <span className="text-xs font-mono text-[#94A3B8]">EU-Central Datacenter (OxyLabs)</span>
              <span className="text-xs font-mono text-[#22C55E] font-bold">24/24 Online</span>
            </div>
            <div className="bg-[#090D16] p-3 rounded border border-[#EF4444]/40 flex justify-between items-center">
              <span className="text-xs font-mono text-[#EF4444]">AP-East Rotating Pool</span>
              <span className="text-xs font-mono text-[#EF4444] font-bold">2 Quarantined (429)</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
