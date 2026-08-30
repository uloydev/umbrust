import { Component, ErrorInfo, ReactNode } from 'react';
import { AlertOctagon, RefreshCw } from 'lucide-react';

interface Props {
  children: ReactNode;
  fallbackTitle?: string;
}

interface State {
  hasError: boolean;
  error: Error | null;
}

export class ErrorBoundary extends Component<Props, State> {
  public state: State = {
    hasError: false,
    error: null,
  };

  public static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  public componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error('ErrorBoundary caught error:', error, errorInfo);
  }

  private handleReset = () => {
    this.setState({ hasError: false, error: null });
  };

  public render() {
    if (this.state.hasError) {
      return (
        <div className="h-full min-h-[300px] flex flex-col items-center justify-center p-8 bg-[#0F172A] border border-[#EF4444]/40 rounded-lg text-center space-y-4 font-mono text-xs shadow-2xl">
          <div className="w-12 h-12 rounded-full bg-red-950/60 border border-red-800/60 text-[#EF4444] flex items-center justify-center">
            <AlertOctagon className="w-6 h-6" />
          </div>
          <div className="space-y-1">
            <h3 className="text-sm font-bold text-[#F8FAFC]">
              {this.props.fallbackTitle || 'Component Execution Error'}
            </h3>
            <p className="text-xs text-[#94A3B8] font-sans max-w-md">
              An unhandled UI exception occurred. The error has been isolated without corrupting workspace memory.
            </p>
            {this.state.error && (
              <pre className="p-2.5 bg-[#090D16] text-[#EF4444] border border-red-900/40 rounded text-[11px] max-w-lg overflow-x-auto text-left mt-2">
                {this.state.error.message}
              </pre>
            )}
          </div>
          <button
            onClick={this.handleReset}
            className="px-4 py-2 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs flex items-center gap-2 cursor-pointer transition-colors shadow-md"
          >
            <RefreshCw className="w-3.5 h-3.5" /> Recover Component View
          </button>
        </div>
      );
    }

    return this.props.children;
  }
}
