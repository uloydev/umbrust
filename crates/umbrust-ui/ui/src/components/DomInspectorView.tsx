import React from 'react';
import { 
  Search, 
  Play, 
  RefreshCw, 
  Copy, 
  Check, 
  FileText, 
  Code, 
  CheckCircle2,
  AlertCircle
} from 'lucide-react';
import { DomInspectionResult, DomNodeData, InjectedSelectorPayload, InspectorRequest } from '../types.ts';
import { api } from '../api/client.ts';
import { Sparkles } from 'lucide-react';

interface DomInspectorViewProps {
  externalRequest?: InspectorRequest | null;
  onInjectSelector?: (payload: InjectedSelectorPayload) => void;
}

export function DomInspectorView({ externalRequest, onInjectSelector }: DomInspectorViewProps) {
  const [targetUrl, setTargetUrl] = React.useState('https://quotes.toscrape.com');
  const [profile, setProfile] = React.useState('chrome');
  const [inspecting, setInspecting] = React.useState(false);
  const [results, setResults] = React.useState<DomInspectionResult | null>(null);
  const [errorMessage, setErrorMessage] = React.useState<string | null>(null);
  const [copiedKey, setCopiedKey] = React.useState<string | null>(null);
  const [selectedNodeIndex, setSelectedNodeIndex] = React.useState<number | null>(0);
  const lastExecutedUrlRef = React.useRef<string | null>(null);

  // Sync external navigation requests (e.g. from SourceNode or DLQ Debug)
  React.useEffect(() => {
    if (externalRequest?.url && externalRequest.url !== lastExecutedUrlRef.current) {
      setTargetUrl(externalRequest.url);
      if (externalRequest.profile) {
        setProfile(externalRequest.profile);
      }
      lastExecutedUrlRef.current = externalRequest.url;
      handleInspect(externalRequest.url, externalRequest.profile || profile);
    }
  }, [externalRequest]);

  React.useEffect(() => {
    if (!results && !externalRequest) {
      handleInspect(targetUrl, profile);
    }
  }, []);

  const handleInspect = async (urlToInspect: string = targetUrl, profileToUse: string = profile) => {
    setInspecting(true);
    setErrorMessage(null);
    try {
      const res = await api.inspectDom(urlToInspect, profileToUse);
      setResults(res);
      setSelectedNodeIndex(0);
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : 'DOM Inspection failed';
      setErrorMessage(msg);
    } finally {
      setInspecting(false);
    }
  };

  const copyToClipboard = (text: string, key: string) => {
    navigator.clipboard.writeText(text);
    setCopiedKey(key);
    setTimeout(() => setCopiedKey(null), 2000);
  };

  return (
    <div className="h-full flex flex-col space-y-4">
      {/* Top Inspection Control Bar */}
      <div className="bg-[#1B2336] p-5 rounded-lg border border-[#475569]/40 space-y-4 shadow-lg">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Search className="w-5 h-5 text-amber-400" />
            <h2 className="font-mono text-sm font-bold text-[#F8FAFC]">Live Zero-Copy DOM Inspector & RAG Extractor</h2>
          </div>
          <div className="flex items-center gap-4 text-xs font-mono">
            <label className="flex items-center gap-2 text-[#94A3B8]">
              <span>TLS Profile:</span>
              <select
                value={profile}
                onChange={(e) => setProfile(e.target.value)}
                className="bg-[#090D16] border border-[#475569]/60 rounded px-2 py-1 text-xs text-[#F8FAFC]"
              >
                <option value="chrome">Chrome 128 (JA4)</option>
                <option value="firefox">Firefox 124</option>
                <option value="safari">Safari 17</option>
              </select>
            </label>
            {results && (
              <span className="text-emerald-400 bg-emerald-950/40 px-2 py-0.5 rounded border border-emerald-800/40">
                HTTP {results.status} • SIMD Arena Live
              </span>
            )}
          </div>
        </div>

        <div className="flex gap-3">
          <input
            type="text"
            value={targetUrl}
            onChange={(e) => setTargetUrl(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && handleInspect()}
            className="flex-1 bg-[#090D16] border border-[#475569]/60 rounded px-3.5 py-2 text-sm font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
            placeholder="https://quotes.toscrape.com"
          />
          <button
            onClick={() => handleInspect(targetUrl, profile)}
            disabled={inspecting}
            className="px-5 py-2 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs font-mono transition-colors flex items-center gap-2 cursor-pointer disabled:opacity-50"
          >
            {inspecting ? <RefreshCw className="w-4 h-4 animate-spin" /> : <Play className="w-4 h-4" />}
            Inspect DOM
          </button>
        </div>

        {errorMessage && (
          <div className="bg-red-950/40 border border-red-800/60 text-red-300 p-3 rounded text-xs font-mono flex items-center gap-2">
            <AlertCircle className="w-4 h-4 shrink-0" />
            <span>{errorMessage}</span>
          </div>
        )}
      </div>

      {/* Main Split Inspector View */}
      {results && (
        <div className="flex-1 grid grid-cols-1 lg:grid-cols-2 gap-4 overflow-hidden min-h-[500px]">
          {/* Left Column: Interactive Element Derivations */}
          <div className="bg-[#1B2336] rounded-lg border border-[#475569]/40 flex flex-col overflow-hidden shadow-lg">
            <div className="px-4 py-3 bg-[#131B2E] border-b border-[#475569]/40 flex items-center justify-between">
              <h3 className="text-xs font-mono font-bold text-[#F8FAFC] flex items-center gap-2">
                <Code className="w-4 h-4 text-amber-400" />
                EXTRACTED ELEMENT NODES ({results.sample_nodes?.length || 0})
              </h3>
              <span className="text-[10px] font-mono text-[#94A3B8]">Click card to inspect selector</span>
            </div>

            <div className="flex-1 overflow-y-auto p-4 space-y-3">
              {results.sample_nodes && results.sample_nodes.length > 0 ? (
                results.sample_nodes.map((node: DomNodeData, i: number) => {
                  const isSelected = selectedNodeIndex === i;
                  return (
                    <div
                      key={i}
                      onClick={() => setSelectedNodeIndex(i)}
                      className={`p-3 rounded border text-xs font-mono transition-all cursor-pointer ${
                        isSelected
                          ? 'bg-[#090D16] border-[#22C55E] ring-1 ring-[#22C55E]'
                          : 'bg-[#090D16]/60 border-[#475569]/40 hover:border-[#475569] hover:bg-[#090D16]'
                      }`}
                    >
                      <div className="flex items-center justify-between mb-2">
                        <div className="flex items-center gap-2">
                          <span className="font-bold text-amber-400">&lt;{node.tag}&gt;</span>
                          {node.class && <span className="text-blue-300 text-[11px]">.{node.class}</span>}
                        </div>
                        <span className="text-[10px] bg-[#1E293B] text-[#22C55E] px-2 py-0.5 rounded font-mono border border-[#22C55E]/30">
                          Match #{i + 1}
                        </span>
                      </div>

                      <p className="text-[#F8FAFC] font-sans text-xs line-clamp-2 mb-3 bg-[#131B2E] p-2 rounded border border-[#475569]/20">
                        {node.text_preview}
                      </p>

                      <div className="space-y-2 pt-2 border-t border-[#475569]/30">
                        <div className="flex items-center justify-between">
                          <span className="text-[#A7F3D0] text-[11px] truncate mr-2 font-mono">
                            CSS: {node.suggested_css}
                          </span>
                          <div className="flex items-center gap-2 shrink-0">
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                copyToClipboard(node.suggested_css, `css-${i}`);
                              }}
                              className="text-[#94A3B8] hover:text-[#F8FAFC] flex items-center gap-1 text-[11px] transition-colors cursor-pointer"
                            >
                              {copiedKey === `css-${i}` ? <Check className="w-3.5 h-3.5 text-[#22C55E]" /> : <Copy className="w-3.5 h-3.5" />}
                              Copy
                            </button>
                            {onInjectSelector && (
                              <button
                                onClick={(e) => {
                                  e.stopPropagation();
                                  const defaultKey = node.class ? node.class.split(/[\s-]+/)[0] : node.tag;
                                  const fieldKey = prompt(`Enter field name for selector "${node.suggested_css}":`, defaultKey) || defaultKey;
                                  onInjectSelector({
                                    selector: node.suggested_css,
                                    fieldKey: fieldKey.replace(/[^a-zA-Z0-9_]/g, '_').toLowerCase(),
                                  });
                                }}
                                className="px-2 py-0.5 bg-[#22C55E]/10 hover:bg-[#22C55E]/20 text-[#22C55E] border border-[#22C55E]/40 rounded text-[11px] font-mono flex items-center gap-1 cursor-pointer transition-colors"
                                title="Send this selector directly to Studio Flow Pipeline"
                              >
                                <Sparkles className="w-3 h-3 text-[#22C55E]" />
                                Inject to Flow
                              </button>
                            )}
                          </div>
                        </div>

                        <div className="flex items-center justify-between">
                          <span className="text-purple-300 text-[11px] truncate mr-2 font-mono">
                            XPath: {node.suggested_xpath}
                          </span>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              copyToClipboard(node.suggested_xpath, `xpath-${i}`);
                            }}
                            className="text-[#94A3B8] hover:text-[#F8FAFC] flex items-center gap-1 text-[11px] transition-colors cursor-pointer"
                          >
                            {copiedKey === `xpath-${i}` ? <Check className="w-3.5 h-3.5 text-[#22C55E]" /> : <Copy className="w-3.5 h-3.5" />}
                            Copy XPath
                          </button>
                        </div>
                      </div>
                    </div>
                  );
                })
              ) : (
                <div className="text-center py-8 text-[#94A3B8] font-mono text-xs">
                  No structural nodes extracted for selector synthesis.
                </div>
              )}
            </div>
          </div>

          {/* Right Column: Zero-Copy Streaming RAG Markdown */}
          <div className="bg-[#1B2336] rounded-lg border border-[#475569]/40 flex flex-col overflow-hidden shadow-lg">
            <div className="px-4 py-3 bg-[#131B2E] border-b border-[#475569]/40 flex items-center justify-between">
              <div className="flex items-center gap-2">
                <FileText className="w-4 h-4 text-[#22C55E]" />
                <h3 className="text-xs font-mono font-bold text-[#F8FAFC]">
                  ZERO-ALLOC RAG MARKDOWN OUTPUT (31x FASTER)
                </h3>
              </div>
              <button
                onClick={() => copyToClipboard(results.clean_markdown, 'rag-md')}
                className="text-xs text-[#22C55E] hover:underline font-mono flex items-center gap-1 cursor-pointer"
              >
                {copiedKey === 'rag-md' ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
                Copy RAG Markdown
              </button>
            </div>

            <div className="p-3 bg-[#0E1524] border-b border-[#475569]/30 flex items-center gap-4 text-xs font-mono text-[#94A3B8]">
              <span className="flex items-center gap-1 text-emerald-400">
                <CheckCircle2 className="w-3.5 h-3.5" /> Clean Markdown AST
              </span>
              <span>Title: <strong className="text-[#F8FAFC] font-sans">{results.title || 'Untitled'}</strong></span>
            </div>

            <pre className="flex-1 bg-[#090D16] p-4 font-mono text-xs text-[#F8FAFC] overflow-y-auto whitespace-pre-wrap leading-relaxed">
              {results.clean_markdown}
            </pre>
          </div>
        </div>
      )}
    </div>
  );
}
