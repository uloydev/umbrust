import React from 'react';
import { 
  ReactFlow, 
  Controls, 
  Background, 
  applyNodeChanges, 
  applyEdgeChanges, 
  Node, 
  Edge,
  NodeChange,
  EdgeChange
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import Editor from '@monaco-editor/react';
import { SourceNode, FetcherNode, ParserNode, GuardNode, SinkNode } from './FlowNodes.tsx';
import { Play, Save, Check } from 'lucide-react';

const nodeTypes = {
  sourceNode: SourceNode,
  fetcherNode: FetcherNode,
  parserNode: ParserNode,
  guardNode: GuardNode,
  sinkNode: SinkNode,
};

const initialNodes: Node[] = [
  {
    id: '1',
    type: 'sourceNode',
    position: { x: 50, y: 30 },
    data: { label: 'Start URLs', sublabel: 'https://store.example.com/catalog' },
  },
  {
    id: '2',
    type: 'fetcherNode',
    position: { x: 50, y: 140 },
    data: { label: 'BoringTLS Impersonator', sublabel: 'Chrome 128 Profile / HTTP2 ALPN' },
  },
  {
    id: '3',
    type: 'parserNode',
    position: { x: 50, y: 260 },
    data: { label: 'Zero-Copy Arena DOM', sublabel: 'CSS: .product-card .pricing .amount' },
  },
  {
    id: '4',
    type: 'guardNode',
    position: { x: 50, y: 380 },
    data: { label: 'Zero-Poison Schema Guard', sublabel: 'PriceContract: [price >= 0.01]' },
  },
  {
    id: '5',
    type: 'sinkNode',
    position: { x: 50, y: 500 },
    data: { label: 'Export Sink', sublabel: 'Redis Cluster Streams + S3 Parquet' },
  },
];

const initialEdges: Edge[] = [
  { id: 'e1-2', source: '1', target: '2', animated: true, style: { stroke: '#22C55E' } },
  { id: 'e2-3', source: '2', target: '3', animated: true, style: { stroke: '#38BDF8' } },
  { id: 'e3-4', source: '3', target: '4', animated: true, style: { stroke: '#FBBF24' } },
  { id: 'e4-5', source: '4', target: '5', animated: true, style: { stroke: '#A855F7' } },
];

const defaultYaml = `version: 1
spider_name: "Enterprise Store Catalog"
concurrency: 8
download_timeout_secs: 15

tls_profile: "chrome_128"
impersonate_http2: true

start_urls:
  - "https://store.example.com/catalog"

selectors:
  container: ".product-card"
  title: "h2.title"
  price: ".pricing .amount"
  sku: "[data-sku]"

schema_guard:
  price:
    type: "f64"
    min: 0.01
    max: 100000.0
  title:
    type: "string"
    min_length: 1

export:
  format: "jsonl"
  sink: "redis://127.0.0.1:6379/stream:tasks"
`;

export function StudioFlowEditor() {
  const [nodes, setNodes] = React.useState<Node[]>(initialNodes);
  const [edges, setEdges] = React.useState<Edge[]>(initialEdges);
  const [yamlCode, setYamlCode] = React.useState(defaultYaml);
  const [saved, setSaved] = React.useState(false);

  const onNodesChange = React.useCallback(
    (changes: NodeChange[]) => setNodes((nds) => applyNodeChanges(changes, nds)),
    []
  );
  const onEdgesChange = React.useCallback(
    (changes: EdgeChange[]) => setEdges((eds) => applyEdgeChanges(changes, eds)),
    []
  );

  const handleSave = () => {
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <div className="h-full flex flex-col space-y-4">
      {/* Header bar */}
      <div className="flex items-center justify-between bg-[#1B2336] p-4 rounded-lg border border-[#475569]/40">
        <div>
          <h2 className="font-mono text-sm font-bold text-[#F8FAFC]">Enterprise Spider Flow IDE</h2>
          <p className="text-xs text-[#94A3B8]">Bidirectional graph node sync with Monaco Declarative Schema Editor</p>
        </div>
        <div className="flex items-center gap-3">
          <button
            onClick={handleSave}
            className="flex items-center gap-1.5 px-3 py-1.5 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs font-mono transition-colors"
          >
            {saved ? <Check className="w-3.5 h-3.5" /> : <Save className="w-3.5 h-3.5" />}
            {saved ? 'Saved to SeaORM' : 'Save Pipeline'}
          </button>
          <button
            onClick={() => alert('Starting live pipeline execution across 4 Tokio pods...')}
            className="flex items-center gap-1.5 px-3 py-1.5 bg-blue-600 hover:bg-blue-500 text-white rounded font-bold text-xs font-mono transition-colors"
          >
            <Play className="w-3.5 h-3.5" />
            Run Test Batch
          </button>
        </div>
      </div>

      {/* Split pane workspace */}
      <div className="flex-1 grid grid-cols-1 lg:grid-cols-2 gap-4 overflow-hidden">
        {/* Left pane: React Flow Canvas */}
        <div className="bg-[#090D16] rounded-lg border border-[#475569]/40 overflow-hidden relative">
          <ReactFlow
            nodes={nodes}
            edges={edges}
            onNodesChange={onNodesChange}
            onEdgesChange={onEdgesChange}
            nodeTypes={nodeTypes}
            fitView
          >
            <Background color="#1E293B" gap={16} />
            <Controls className="bg-[#1B2336] border-[#475569] fill-white" />
          </ReactFlow>
        </div>

        {/* Right pane: Monaco YAML Editor */}
        <div className="bg-[#090D16] rounded-lg border border-[#475569]/40 overflow-hidden flex flex-col">
          <div className="px-4 py-2 bg-[#131B2E] border-b border-[#475569]/40 text-xs font-mono text-[#94A3B8] flex justify-between items-center">
            <span>spider-config.yaml</span>
            <span className="text-[10px] text-emerald-400">Validated JSONSchema Invariants</span>
          </div>
          <div className="flex-1">
            <Editor
              height="100%"
              language="yaml"
              theme="vs-dark"
              value={yamlCode}
              onChange={(v) => setYamlCode(v || '')}
              options={{
                fontFamily: 'JetBrains Mono',
                fontSize: 12,
                minimap: { enabled: false },
                scrollBeyondLastLine: false,
                lineNumbers: 'on',
              }}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
