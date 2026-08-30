import { Handle, Position } from '@xyflow/react';
import { 
  Globe, 
  Cpu, 
  Search, 
  ShieldCheck, 
  Database, 
  Bot
} from 'lucide-react';

interface CustomNodeProps {
  data: {
    label: string;
    sublabel?: string;
    badge?: string;
    details?: string;
    status?: 'active' | 'idle' | 'warning';
    onInspectUrl?: (url: string) => void;
  };
}

export function SourceNode({ data }: CustomNodeProps) {
  const urlToInspect = data.sublabel?.startsWith('http') ? data.sublabel : 'https://store.example.com/catalog';

  return (
    <div className="bg-[#1B2336] border border-[#22C55E]/60 rounded-md p-3.5 w-72 shadow-lg text-xs font-mono transition-all hover:border-[#22C55E] hover:shadow-[0_0_15px_rgba(34,197,94,0.15)]">
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-2 text-[#22C55E] font-bold">
          <Globe className="w-4 h-4" />
          <span>{data.label}</span>
        </div>
        <span className="text-[10px] bg-[#22C55E]/10 text-[#22C55E] px-1.5 py-0.5 rounded border border-[#22C55E]/30">SOURCE</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate flex items-center justify-between">
        <span className="truncate flex-1">{data.sublabel}</span>
        {data.onInspectUrl && (
          <button
            onClick={(e) => {
              e.stopPropagation();
              data.onInspectUrl?.(urlToInspect);
            }}
            className="ml-1 text-[10px] text-amber-400 hover:text-amber-300 bg-amber-950/40 hover:bg-amber-900/60 px-1.5 py-0.5 rounded border border-amber-800/40 flex items-center gap-1 cursor-pointer transition-colors"
            title="Inspect this URL in Zero-Copy DOM Inspector"
          >
            <Search className="w-3 h-3 text-amber-400" />
            Inspect
          </button>
        )}
      </div>
      {data.badge && (
        <div className="text-[10px] text-emerald-300 mt-2 bg-emerald-950/40 px-2 py-0.5 rounded border border-emerald-800/40 font-mono">
          {data.badge}
        </div>
      )}
      <Handle 
        type="source" 
        position={Position.Bottom} 
        className="w-3 h-3 bg-[#22C55E] border-2 border-[#0F172A] -bottom-1.5" 
      />
    </div>
  );
}

export function FetcherNode({ data }: CustomNodeProps) {
  return (
    <div className="bg-[#1B2336] border border-blue-500/60 rounded-md p-3.5 w-72 shadow-lg text-xs font-mono transition-all hover:border-blue-400 hover:shadow-[0_0_15px_rgba(59,130,246,0.15)]">
      <Handle 
        type="target" 
        position={Position.Top} 
        className="w-3 h-3 bg-blue-500 border-2 border-[#0F172A] -top-1.5" 
      />
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-2 text-blue-400 font-bold">
          <Cpu className="w-4 h-4" />
          <span>{data.label}</span>
        </div>
        <span className="text-[10px] bg-blue-500/10 text-blue-400 px-1.5 py-0.5 rounded border border-blue-500/30">TRANSPORT</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-blue-300 mt-2 bg-blue-950/40 px-2 py-0.5 rounded border border-blue-800/40 font-mono">
        {data.badge || 'JA4: t13d1516h2_8daaf6152771'}
      </div>
      <Handle 
        type="source" 
        position={Position.Bottom} 
        className="w-3 h-3 bg-blue-500 border-2 border-[#0F172A] -bottom-1.5" 
      />
    </div>
  );
}

export function ParserNode({ data }: CustomNodeProps) {
  return (
    <div className="bg-[#1B2336] border border-amber-500/60 rounded-md p-3.5 w-72 shadow-lg text-xs font-mono transition-all hover:border-amber-400 hover:shadow-[0_0_15px_rgba(245,158,11,0.15)]">
      <Handle 
        type="target" 
        position={Position.Top} 
        className="w-3 h-3 bg-amber-500 border-2 border-[#0F172A] -top-1.5" 
      />
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-2 text-amber-400 font-bold">
          <Search className="w-4 h-4" />
          <span>{data.label}</span>
        </div>
        <span className="text-[10px] bg-amber-500/10 text-amber-400 px-1.5 py-0.5 rounded border border-amber-500/30">PARSER</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-amber-300 mt-2 bg-amber-950/40 px-2 py-0.5 rounded border border-amber-800/40 font-mono">
        {data.badge || 'Arena Latency: 0.08ms (SIMD)'}
      </div>
      <Handle 
        type="source" 
        position={Position.Bottom} 
        className="w-3 h-3 bg-amber-500 border-2 border-[#0F172A] -bottom-1.5" 
      />
    </div>
  );
}

export function GuardNode({ data }: CustomNodeProps) {
  return (
    <div className="bg-[#1B2336] border border-purple-500/60 rounded-md p-3.5 w-72 shadow-lg text-xs font-mono transition-all hover:border-purple-400 hover:shadow-[0_0_15px_rgba(168,85,247,0.15)]">
      <Handle 
        type="target" 
        position={Position.Top} 
        className="w-3 h-3 bg-purple-500 border-2 border-[#0F172A] -top-1.5" 
      />
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-2 text-purple-400 font-bold">
          <ShieldCheck className="w-4 h-4" />
          <span>{data.label}</span>
        </div>
        <span className="text-[10px] bg-purple-500/10 text-purple-400 px-1.5 py-0.5 rounded border border-purple-500/30">SCHEMA GUARD</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-purple-300 mt-2 bg-purple-950/40 px-2 py-0.5 rounded border border-purple-800/40 font-mono">
        {data.badge || '0% Silent Poisoning Guarantee'}
      </div>
      <Handle 
        type="source" 
        position={Position.Bottom} 
        className="w-3 h-3 bg-purple-500 border-2 border-[#0F172A] -bottom-1.5" 
      />
    </div>
  );
}

export function BrowserSolverNode({ data }: CustomNodeProps) {
  return (
    <div className="bg-[#1B2336] border border-pink-500/60 rounded-md p-3.5 w-72 shadow-lg text-xs font-mono transition-all hover:border-pink-400 hover:shadow-[0_0_15px_rgba(236,72,153,0.15)]">
      <Handle 
        type="target" 
        position={Position.Top} 
        className="w-3 h-3 bg-pink-500 border-2 border-[#0F172A] -top-1.5" 
      />
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-2 text-pink-400 font-bold">
          <Bot className="w-4 h-4" />
          <span>{data.label}</span>
        </div>
        <span className="text-[10px] bg-pink-500/10 text-pink-400 px-1.5 py-0.5 rounded border border-pink-500/30">CDP SOLVER</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-pink-300 mt-2 bg-pink-950/40 px-2 py-0.5 rounded border border-pink-800/40 font-mono">
        {data.badge || 'Turnstile / Cloudflare Solver'}
      </div>
      <Handle 
        type="source" 
        position={Position.Bottom} 
        className="w-3 h-3 bg-pink-500 border-2 border-[#0F172A] -bottom-1.5" 
      />
    </div>
  );
}

export function SinkNode({ data }: CustomNodeProps) {
  return (
    <div className="bg-[#1B2336] border border-cyan-500/60 rounded-md p-3.5 w-72 shadow-lg text-xs font-mono transition-all hover:border-cyan-400 hover:shadow-[0_0_15px_rgba(6,182,212,0.15)]">
      <Handle 
        type="target" 
        position={Position.Top} 
        className="w-3 h-3 bg-cyan-500 border-2 border-[#0F172A] -top-1.5" 
      />
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-2 text-cyan-400 font-bold">
          <Database className="w-4 h-4" />
          <span>{data.label}</span>
        </div>
        <span className="text-[10px] bg-cyan-500/10 text-cyan-400 px-1.5 py-0.5 rounded border border-cyan-500/30">EXPORT SINK</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-cyan-300 mt-2 bg-cyan-950/40 px-2 py-0.5 rounded border border-cyan-800/40 font-mono">
        {data.badge || 'Target: Redis Streams / S3 Parquet'}
      </div>
    </div>
  );
}
