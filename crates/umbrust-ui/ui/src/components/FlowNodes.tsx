import { Handle, Position } from '@xyflow/react';
import { Globe, Cpu, Search, ShieldCheck, Database } from 'lucide-react';

interface NodeProps {
  data: {
    label: string;
    sublabel?: string;
    details?: string;
    status?: string;
  };
}

export function SourceNode({ data }: NodeProps) {
  return (
    <div className="bg-[#1B2336] border-2 border-emerald-500 rounded-lg p-3 w-64 shadow-xl text-xs font-mono">
      <div className="flex items-center gap-2 text-emerald-400 font-bold mb-1">
        <Globe className="w-4 h-4" />
        <span>{data.label}</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <Handle type="source" position={Position.Bottom} className="w-3 h-3 bg-emerald-500 border-2 border-[#0F172A]" />
    </div>
  );
}

export function FetcherNode({ data }: NodeProps) {
  return (
    <div className="bg-[#1B2336] border-2 border-blue-500 rounded-lg p-3 w-64 shadow-xl text-xs font-mono">
      <Handle type="target" position={Position.Top} className="w-3 h-3 bg-blue-500 border-2 border-[#0F172A]" />
      <div className="flex items-center gap-2 text-blue-400 font-bold mb-1">
        <Cpu className="w-4 h-4" />
        <span>{data.label}</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-blue-300 mt-1 bg-blue-950/40 px-1.5 py-0.5 rounded border border-blue-800/40">
        JA4: t13d1516h2_...
      </div>
      <Handle type="source" position={Position.Bottom} className="w-3 h-3 bg-blue-500 border-2 border-[#0F172A]" />
    </div>
  );
}

export function ParserNode({ data }: NodeProps) {
  return (
    <div className="bg-[#1B2336] border-2 border-amber-500 rounded-lg p-3 w-64 shadow-xl text-xs font-mono">
      <Handle type="target" position={Position.Top} className="w-3 h-3 bg-amber-500 border-2 border-[#0F172A]" />
      <div className="flex items-center gap-2 text-amber-400 font-bold mb-1">
        <Search className="w-4 h-4" />
        <span>{data.label}</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-amber-300 mt-1 bg-amber-950/40 px-1.5 py-0.5 rounded border border-amber-800/40">
        Arena Latency: 0.08ms
      </div>
      <Handle type="source" position={Position.Bottom} className="w-3 h-3 bg-amber-500 border-2 border-[#0F172A]" />
    </div>
  );
}

export function GuardNode({ data }: NodeProps) {
  return (
    <div className="bg-[#1B2336] border-2 border-purple-500 rounded-lg p-3 w-64 shadow-xl text-xs font-mono">
      <Handle type="target" position={Position.Top} className="w-3 h-3 bg-purple-500 border-2 border-[#0F172A]" />
      <div className="flex items-center gap-2 text-purple-400 font-bold mb-1">
        <ShieldCheck className="w-4 h-4" />
        <span>{data.label}</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-purple-300 mt-1 bg-purple-950/40 px-1.5 py-0.5 rounded border border-purple-800/40">
        Invariants: [price &gt; 0, ticker != ""]
      </div>
      <Handle type="source" position={Position.Bottom} className="w-3 h-3 bg-purple-500 border-2 border-[#0F172A]" />
    </div>
  );
}

export function SinkNode({ data }: NodeProps) {
  return (
    <div className="bg-[#1B2336] border-2 border-cyan-500 rounded-lg p-3 w-64 shadow-xl text-xs font-mono">
      <Handle type="target" position={Position.Top} className="w-3 h-3 bg-cyan-500 border-2 border-[#0F172A]" />
      <div className="flex items-center gap-2 text-cyan-400 font-bold mb-1">
        <Database className="w-4 h-4" />
        <span>{data.label}</span>
      </div>
      <div className="text-[#94A3B8] text-[11px] truncate">{data.sublabel}</div>
      <div className="text-[10px] text-cyan-300 mt-1 bg-cyan-950/40 px-1.5 py-0.5 rounded border border-cyan-800/40">
        Target: Redis Streams / S3 Parquet
      </div>
    </div>
  );
}
