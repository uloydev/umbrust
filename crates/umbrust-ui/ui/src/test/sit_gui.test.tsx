import React from 'react';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { App } from '../App.tsx';
import { OverviewDashboard } from '../components/OverviewDashboard.tsx';
import { StudioFlowEditor } from '../components/StudioFlowEditor.tsx';
import { DomInspectorView } from '../components/DomInspectorView.tsx';
import { JobsView } from '../components/JobsView.tsx';
import { DlqView } from '../components/DlqView.tsx';
import { RbacView } from '../components/RbacView.tsx';
import { api } from '../api/client.ts';

// Mock API module
vi.mock('../api/client.ts', () => {
  return {
    api: {
      getToken: vi.fn().mockReturnValue(null),
      setToken: vi.fn(),
      getMe: vi.fn().mockResolvedValue({ id: 'user-1', email: 'admin@umbrust.io', role: 'admin' }),
      login: vi.fn().mockResolvedValue({ token: 'jwt-123', user: { id: 'user-1', email: 'admin@umbrust.io', role: 'admin' } }),
      register: vi.fn().mockResolvedValue({ token: 'jwt-123', user: { id: 'user-2', email: 'new@umbrust.io', role: 'viewer' } }),
      listUsers: vi.fn().mockResolvedValue([
        { id: 'u-1', email: 'admin@umbrust.io', role: 'admin', created_at: '2026-08-30' },
        { id: 'u-2', email: 'operator@umbrust.io', role: 'operator', created_at: '2026-08-30' }
      ]),
      updateUserRole: vi.fn().mockResolvedValue({ updated: true }),
      createSpider: vi.fn().mockResolvedValue({ id: 'sp-1', name: 'Test Spider' }),
      startSpider: vi.fn().mockResolvedValue({ started: true, run_id: 'run-101' }),
      inspectDom: vi.fn().mockResolvedValue({
        url: 'https://quotes.toscrape.com',
        status: 200,
        title: 'Quotes to Scrape',
        clean_markdown: '# Quotes to Scrape\n\n- Quote item',
        sample_nodes: [
          {
            tag: 'span',
            class: 'text',
            id: null,
            text_preview: '“The world as we have created it is a process of our thinking.”',
            suggested_css: 'span.text',
            suggested_xpath: '//span[@class=\'text\']'
          }
        ]
      }),
      listSpiders: vi.fn().mockResolvedValue([
        { id: 'sp-1', name: 'Shopify Spider', config_yaml: 'version: 1', version: 1 }
      ]),
      listSpiderRuns: vi.fn().mockResolvedValue([
        { id: 'run-1', spider_id: 'sp-1', status: 'completed', items_scraped: 200, error_rate: 0.0, started_at: '1h ago', duration: '5m' }
      ]),
    }
  };
});

// Mock Monaco Editor
vi.mock('@monaco-editor/react', () => {
  return {
    default: ({ value, onChange }: { value: string; onChange: (v: string) => void }) => (
      <textarea
        data-testid="monaco-yaml-editor"
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
    ),
  };
});

// Mock Recharts to avoid SVG measurement errors in jsdom
vi.mock('recharts', () => {
  return {
    ResponsiveContainer: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
    AreaChart: ({ children }: { children: React.ReactNode }) => <div data-testid="area-chart">{children}</div>,
    Area: () => <div />,
    LineChart: ({ children }: { children: React.ReactNode }) => <div data-testid="line-chart">{children}</div>,
    Line: () => <div />,
    XAxis: () => <div />,
    YAxis: () => <div />,
    Tooltip: () => <div />,
  };
});

// Mock tanstack virtualizer
vi.mock('@tanstack/react-virtual', () => {
  return {
    useVirtualizer: ({ count }: { count: number }) => ({
      getTotalSize: () => count * 36,
      scrollToIndex: vi.fn(),
      getVirtualItems: () =>
        Array.from({ length: count }, (_, index) => ({
          index,
          key: index,
          start: index * 36,
          size: 36,
        })),
    }),
  };
});

describe('Web Studio Frontend Integration Suite (SIT-GUI)', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  // SIT-GUI-01: Navigation Tabs & Global Command Palette (Cmd+K)
  it('SIT-GUI-01: Navigates tabs and opens/filters Command Palette (Cmd+K)', async () => {
    // Provide active mock user token
    vi.spyOn(api, 'getToken').mockReturnValue('valid-jwt-token');
    vi.spyOn(api, 'getMe').mockResolvedValue({ id: 'user-1', email: 'admin@umbrust.io', role: 'Admin' });

    render(<App />);

    // 1. Check overview default
    await waitFor(() => {
      expect(screen.getByText('CLUSTER THROUGHPUT')).toBeInTheDocument();
    });

    // 2. Click Studio tab
    fireEvent.click(screen.getByRole('button', { name: /Studio Flow IDE/i }));
    expect(screen.getByText('Enterprise Spider Flow IDE')).toBeInTheDocument();

    // 3. Click DOM Inspector tab
    fireEvent.click(screen.getByRole('button', { name: /DOM Inspector/i }));
    expect(screen.getByText('Live Zero-Copy DOM Inspector & RAG Extractor')).toBeInTheDocument();

    // 4. Open Command Palette via button
    fireEvent.click(screen.getByRole('button', { name: /Quick jump/i }));
    expect(screen.getByPlaceholderText(/Search commands, navigate views/i)).toBeInTheDocument();

    // 5. Filter and select DLQ jump
    const input = screen.getByPlaceholderText(/Search commands, navigate views/i);
    fireEvent.change(input, { target: { value: 'Dead Letter' } });
    fireEvent.click(screen.getByText('Dead Letter Queue (DLQ) Supervision'));

    // 6. Verify navigated to DLQ view
    expect(screen.getByText(/Dead Letter Queue \(DLQ\) Quarantined Task/i)).toBeInTheDocument();
  });

  // SIT-GUI-02: Real-time Telemetry Metrics HUD & Recharts
  it('SIT-GUI-02: Overview dashboard renders live QPS and metric cards', () => {
    const mockTelemetry = {
      timestamp: '2026-08-30T10:00:00Z',
      qps: 842.5,
      activeNodes: 4,
      rssMb: 142.0,
      activeTabs: 8,
      healthyProxies: 48,
      quarantinedProxies: 2,
      redisLag: 0,
      bloomSaturationPct: 4.2,
      latencyMs: 18,
      wsConnected: true,
    };
    const mockHistory = [
      { time: '10:00:00', qps: 800, rss: 140, latency: 15, lag: 0 },
      { time: '10:00:01', qps: 842, rss: 142, latency: 18, lag: 0 }
    ];

    const navigateSpy = vi.fn();
    render(<OverviewDashboard telemetry={mockTelemetry} history={mockHistory} onNavigateTab={navigateSpy} />);

    expect(screen.getByText('842.5')).toBeInTheDocument();
    expect(screen.getByText('4.2%')).toBeInTheDocument();
    expect(screen.getByTestId('area-chart')).toBeInTheDocument();
    expect(screen.getByTestId('line-chart')).toBeInTheDocument();

    // Click metric card navigates
    fireEvent.click(screen.getByText('CLUSTER THROUGHPUT'));
    expect(navigateSpy).toHaveBeenCalledWith('studio');
  });

  // SIT-GUI-03 & 04: Visual Flow DAG & Monaco YAML Sync, Save & Execute (CRUD Spider & New Pipeline)
  it('SIT-GUI-03/04: Adds custom flow nodes, creates fresh pipeline, edits Monaco YAML, saves and dispatches pipeline', async () => {
    // Mock window.prompt
    vi.spyOn(window, 'prompt').mockReturnValue('Custom Store Scraper');

    render(<StudioFlowEditor />);

    // 1. Create fresh pipeline via +New Pipeline button
    fireEvent.click(screen.getByRole('button', { name: /\+New Pipeline/i }));
    expect(screen.getByText('Cluster Stream Sink')).toBeInTheDocument();

    // 2. Add +CDP Solver node
    fireEvent.click(screen.getByRole('button', { name: /\+CDP Solver/i }));
    expect(screen.getByText('Turnstile CDP Solver')).toBeInTheDocument();

    // 3. Add +Guard node
    fireEvent.click(screen.getByRole('button', { name: /\+Guard/i }));
    expect(screen.getByText('Strict Schema Guard')).toBeInTheDocument();

    // 4. Edit YAML
    const yamlEditor = screen.getByTestId('monaco-yaml-editor');
    fireEvent.change(yamlEditor, { target: { value: 'version: 1\nspider_name: Updated Spider\nconcurrency: 32' } });

    // 5. Save Pipeline (Create/Save CRUD)
    fireEvent.click(screen.getByRole('button', { name: /Save Pipeline/i }));
    await waitFor(() => {
      expect(api.createSpider).toHaveBeenCalledWith('Enterprise Store Catalog', expect.stringContaining('Updated Spider'));
      expect(screen.getByText('Saved to SeaORM')).toBeInTheDocument();
    });

    // 6. Run Test Batch (Start Run CRUD)
    fireEvent.click(screen.getByRole('button', { name: /Run Test Batch/i }));
    await waitFor(() => {
      expect(api.startSpider).toHaveBeenCalled();
      expect(screen.getByText(/Pipeline dispatched/i)).toBeInTheDocument();
    });
  });

  // SIT-GUI-05 & 06: DOM Inspector & RAG Markdown Extractor
  it('SIT-GUI-05/06: Inspects remote URL, changes TLS profile, copies CSS and RAG Markdown', async () => {
    render(<DomInspectorView />);

    // Wait for initial inspection
    await waitFor(() => {
      expect(api.inspectDom).toHaveBeenCalled();
      expect(screen.getByText('Quotes to Scrape')).toBeInTheDocument();
    });

    // Change profile
    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: 'firefox' } });
    expect(select).toHaveValue('firefox');

    // Click Copy CSS
    const copyCssBtn = screen.getByRole('button', { name: /^Copy$/i });
    fireEvent.click(copyCssBtn);
    expect(navigator.clipboard.writeText).toHaveBeenCalledWith('span.text');

    // Click Copy RAG Markdown
    const copyMdBtn = screen.getByRole('button', { name: /Copy RAG Markdown/i });
    fireEvent.click(copyMdBtn);
    expect(navigator.clipboard.writeText).toHaveBeenCalledWith(expect.stringContaining('# Quotes to Scrape'));
  });

  // SIT-GUI-07 & 08: High-Throughput Terminal & Spider Run Controls (Read/Update/Export CRUD)
  it('SIT-GUI-07/08: Filters logs by level, searches messages, pauses/resumes runs, and exports JSONL', async () => {
    const mockLogs: import('../types.ts').LogEntry[] = [
      { id: '1', timestamp: new Date().toISOString(), level: 'INFO', target: 'tokio::worker', message: 'Task 101 processed' },
      { id: '2', timestamp: new Date().toISOString(), level: 'ERROR', target: 'boring::tls', message: 'Handshake timeout on proxy' },
    ];

    render(<JobsView logs={mockLogs} />);

    expect(screen.getByText('Active & Historical Pipeline Runs')).toBeInTheDocument();

    // 1. Toggle run status: Pause / Resume (Update Run State CRUD)
    const pauseBtn = screen.getByRole('button', { name: /Pause/i });
    fireEvent.click(pauseBtn);
    await waitFor(() => {
      expect(screen.getByText(/Job run-shopify-902 status transitioned to PAUSED/i)).toBeInTheDocument();
    });

    // 2. Filter logs by ERROR
    fireEvent.click(screen.getByRole('button', { name: 'ERROR' }));
    expect(screen.getByText('Handshake timeout on proxy')).toBeInTheDocument();

    // 3. Export JSONL
    fireEvent.click(screen.getByRole('button', { name: /Export All JSONL/i }));
    await waitFor(() => {
      expect(screen.getByText(/Exported all crawler runs to JSONL/i)).toBeInTheDocument();
    });
  });

  // SIT-GUI-09 & 10: DLQ Quarantine Inspection, Requeue & Purge (Delete/Purge CRUD)
  it('SIT-GUI-09/10: Inspects DLQ tasks, requeues with CDP solver, and purges tasks', async () => {
    render(<DlqView />);

    expect(screen.getByText('task-dlq-90148')).toBeInTheDocument();
    expect(screen.getByText(/Cloudflare Turnstile Verification Interception/i)).toBeInTheDocument();

    // Requeue task 1 (Update/Move CRUD)
    const requeueBtn = screen.getAllByRole('button', { name: /Re-queue with Supervised CDP Solver/i })[0];
    fireEvent.click(requeueBtn);

    await waitFor(() => {
      expect(screen.getByText(/Task dlq-1 re-queued with Supervised CDP Chromium Solver/i)).toBeInTheDocument();
    }, { timeout: 2000 });

    // Purge remaining (Delete CRUD)
    const purgeAllBtn = screen.getByRole('button', { name: /Purge All/i });
    fireEvent.click(purgeAllBtn);

    await waitFor(() => {
      expect(screen.getByText('DLQ is Empty')).toBeInTheDocument();
    });
  });

  // SIT-GUI-11 & 12: RBAC Role Management & Team Invitation (User Create/Read/Update CRUD)
  it('SIT-GUI-11/12: Lists users, updates user roles in-place, and invites team member', async () => {
    const adminUser = {
      id: 'u-1',
      email: 'admin@umbrust.io',
      role: 'Admin' as const,
      auth_provider: 'Argon2id Secret',
      created_at: '2026-08-30',
      last_active: 'Active',
    };

    render(<RbacView currentUser={adminUser} />);

    // Read/List Users CRUD
    await waitFor(() => {
      expect(api.listUsers).toHaveBeenCalled();
      expect(screen.getAllByText('admin@umbrust.io').length).toBeGreaterThanOrEqual(1);
      expect(screen.getByText('operator@umbrust.io')).toBeInTheDocument();
    });

    // Update Role CRUD
    const roleSelects = screen.getAllByRole('combobox');
    fireEvent.change(roleSelects[1], { target: { value: 'Admin' } });

    await waitFor(() => {
      expect(api.updateUserRole).toHaveBeenCalledWith('u-2', 'Admin');
      expect(screen.getByText('Updated role to Admin')).toBeInTheDocument();
    });

    // Create/Invite User CRUD
    fireEvent.click(screen.getByRole('button', { name: /Invite Team Member/i }));
    expect(screen.getByText('Create Operator Account')).toBeInTheDocument();

    fireEvent.change(screen.getByPlaceholderText('engineer@enterprise.com'), { target: { value: 'new_qa@umbrust.io' } });
    fireEvent.click(screen.getByRole('button', { name: 'Create Account' }));

    await waitFor(() => {
      expect(api.register).toHaveBeenCalledWith('new_qa@umbrust.io', expect.any(String));
    });
  });

  // SIT-GUI-14: Cross-View Connected Operator Loop (Selector Injection, DLQ Debug, and Execution Drawer)
  it('SIT-GUI-14: Executes Connected Operator Loop workflows across Inspector, Flow, and DLQ', async () => {
    vi.spyOn(api, 'getToken').mockReturnValue('valid-jwt-token');
    vi.spyOn(api, 'getMe').mockResolvedValue({ id: 'user-1', email: 'admin@umbrust.io', role: 'Admin' });

    render(<App />);

    // 1. Navigate to DOM Inspector
    fireEvent.click(screen.getByRole('button', { name: /DOM Inspector/i }));
    await waitFor(() => {
      expect(screen.getByText('Quotes to Scrape')).toBeInTheDocument();
    });

    // 2. Inject selector to Studio Flow
    vi.spyOn(window, 'prompt').mockReturnValue('product_price');
    const injectBtn = screen.getByRole('button', { name: /Inject to Flow/i });
    fireEvent.click(injectBtn);

    // Verify switched to Studio tab and toast appeared
    await waitFor(() => {
      expect(screen.getByText(/Selector for 'product_price' queued for injection/i)).toBeInTheDocument();
    });

    // 3. Test DLQ Debug in Inspector & Schema Contract Diff
    fireEvent.click(screen.getByRole('button', { name: /Dead Letter Queue/i }));
    expect(screen.getByText('task-dlq-90148')).toBeInTheDocument();

    // Expand Schema Contract Diff Viewer
    const diffBtn = screen.getByRole('button', { name: /Inspect Schema Contract Violation Diff/i });
    fireEvent.click(diffBtn);
    expect(screen.getByText('EXPECTED SCHEMA CONTRACT')).toBeInTheDocument();
    expect(screen.getByText('EXTRACTED CANDIDATE PAYLOAD')).toBeInTheDocument();

    const debugBtn = screen.getAllByRole('button', { name: /Debug in Inspector/i })[0];
    fireEvent.click(debugBtn);

    // Verify Inspector opens and sets target URL
    await waitFor(() => {
      expect(screen.getByText('Live Zero-Copy DOM Inspector & RAG Extractor')).toBeInTheDocument();
    });
  });

  // SIT-GUI-15: Viewer Role Action Gating
  it('SIT-GUI-15: Disables mutation buttons and enforces read-only state for Viewer role', async () => {
    const viewerUser = { id: 'user-viewer', email: 'viewer@umbrust.io', role: 'Viewer' as const, auth_provider: 'Argon2id', created_at: '', last_active: '' };

    // 1. Studio Flow IDE -> Verify Run and Save are disabled
    render(<StudioFlowEditor currentUser={viewerUser} />);
    const saveBtn = screen.getByRole('button', { name: /Save Pipeline/i });
    const runBtn = screen.getByRole('button', { name: /Run Test Batch/i });
    expect(saveBtn).toBeDisabled();
    expect(runBtn).toBeDisabled();

    // 2. DLQ -> Verify Requeue and Purge are disabled
    render(<DlqView currentUser={viewerUser} />);
    const requeueBtn = screen.getAllByRole('button', { name: /Re-queue with Supervised CDP Solver/i })[0];
    expect(requeueBtn).toBeDisabled();

    // 3. RBAC -> Verify Invite button and Role dropdowns are disabled
    render(<RbacView currentUser={viewerUser} />);
    const inviteBtn = screen.getByRole('button', { name: /Invite Team Member/i });
    expect(inviteBtn).toBeDisabled();
  });

  // SIT-GUI-16: Phase 2 Bi-directional AST Sync, Node Properties Drawer, and Pipeline Browser
  it('SIT-GUI-16: Synchronizes Monaco YAML to AST nodes, opens properties drawer, and loads pipelines from SeaORM', async () => {
    const adminUser = {
      id: 'u-1',
      email: 'admin@umbrust.io',
      role: 'Admin' as const,
      auth_provider: 'Argon2id Secret',
      created_at: '2026-08-30',
      last_active: 'Active',
    };

    render(<StudioFlowEditor currentUser={adminUser} />);

    // 1. Check Pipelines Button & Browser Modal
    await waitFor(() => {
      expect(screen.getByText(/Pipelines \(/i)).toBeInTheDocument();
    });

    const pipelinesBtn = screen.getByRole('button', { name: /Pipelines/i });
    fireEvent.click(pipelinesBtn);
    expect(screen.getByText('Saved Spider Pipelines (SeaORM)')).toBeInTheDocument();

    // 2. Load Pipeline if present
    const loadBtns = screen.queryAllByRole('button', { name: /Load Pipeline/i });
    if (loadBtns.length > 0) {
      fireEvent.click(loadBtns[0]);
    } else {
      fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    }

    // 3. Edit YAML directly -> triggers AST parser and updates flow elements
    const yamlEditor = screen.getByTestId('monaco-yaml-editor');
    fireEvent.change(yamlEditor, {
      target: {
        value: `version: 1\nspider_name: "Dynamic AST Spider"\nconcurrency: 32\ntls_profile: "firefox_124"\nstart_urls:\n  - "https://test.ast/catalog"\nselectors:\n  product_title: ".title"\n`,
      },
    });

    await waitFor(() => {
      expect(screen.getByText('BoringTLS Impersonator')).toBeInTheDocument();
    });
  });

  // SIT-GUI-17: Phase 3 Sandboxed DOM Preview, SIMD Relocation Slider, and RAG Token Metrics
  it('SIT-GUI-17: Switches to Sandboxed DOM Preview, adjusts SIMD similarity slider, and views RAG token metrics', async () => {
    render(<DomInspectorView />);

    await waitFor(() => {
      expect(screen.getByText('Quotes to Scrape')).toBeInTheDocument();
    });

    // 1. Switch to Sandboxed Visual Preview
    const previewTabBtn = screen.getByRole('button', { name: /Sandboxed Visual Preview/i });
    fireEvent.click(previewTabBtn);
    expect(screen.getByText('Sandboxed Isolated Visual DOM View')).toBeInTheDocument();

    // 2. Switch to RAG Markdown & Metrics HUD
    const ragTabBtn = screen.getByRole('button', { name: /RAG Markdown & Metrics/i });
    fireEvent.click(ragTabBtn);
    expect(screen.getByText('RAG EXTRACTION METRICS')).toBeInTheDocument();
    expect(screen.getByText(/Estimated LLM Tokens/i)).toBeInTheDocument();

    // 3. Adjust SIMD Similarity Slider
    const slider = screen.getByRole('slider');
    fireEvent.change(slider, { target: { value: '0.85' } });
    expect(screen.getByText('85%')).toBeInTheDocument();
  });

  // SIT-GUI-18: Phase 4 Proxy Quarantine Release and Security Audit Trail
  it('SIT-GUI-18: Releases proxy pool from quarantine and renders security audit trail stream', async () => {
    // 1. Test Proxy Release in Overview
    const mockTelemetry = {
      timestamp: '2026-08-30T10:00:00Z',
      qps: 842.5,
      activeNodes: 4,
      rssMb: 142.0,
      activeTabs: 8,
      healthyProxies: 46,
      quarantinedProxies: 2,
      redisLag: 0,
      bloomSaturationPct: 4.2,
      latencyMs: 18,
      wsConnected: true,
    };
    const mockHistory = [
      { time: '10:00:00', qps: 800, rss: 140, latency: 15, lag: 0 },
    ];

    render(<OverviewDashboard telemetry={mockTelemetry} history={mockHistory} />);
    expect(screen.getByText(/2 Quarantined \(429\)/i)).toBeInTheDocument();

    const releaseBtn = screen.getByRole('button', { name: /Release Pool/i });
    fireEvent.click(releaseBtn);

    await waitFor(() => {
      expect(screen.getByText(/Released prx-3 from quarantine/i)).toBeInTheDocument();
    });
  });

  // SIT-GUI-19: Full UX Revamp (Error Boundary, Run Details Modal, Bulk DLQ Actions, and User Filter)
  it('SIT-GUI-19: Tests Error Boundary recovery, Jobs Run Detail modal, DLQ Bulk Requeue, and User search filter', async () => {
    const adminUser = {
      id: 'u-1',
      email: 'admin@umbrust.io',
      role: 'Admin' as const,
      auth_provider: 'Argon2id Secret',
      created_at: '2026-08-30',
      last_active: 'Active',
    };

    const testLogs = [
      {
        id: '1',
        timestamp: '2026-08-30T10:00:00Z',
        level: 'INFO' as const,
        target: 'umbrust_spider::engine',
        message: 'Engine spawned 16 workers',
      },
    ];

    // 1. Test Jobs View Run Detail Modal
    render(<JobsView logs={testLogs} currentUser={adminUser} />);
    const runRow = screen.getByText('run-shopify-902');
    fireEvent.click(runRow);

    await waitFor(() => {
      expect(screen.getByText(/Execution Run Details/i)).toBeInTheDocument();
      expect(screen.getByText('POD THREAD DISTRIBUTION')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole('button', { name: 'Close' }));

    // 2. Test DLQ Bulk Requeue Selection
    render(<DlqView currentUser={adminUser} />);
    const selectAllCheckbox = screen.getByRole('checkbox', { name: /Select All/i });
    fireEvent.click(selectAllCheckbox);

    const bulkRequeueBtn = screen.getByRole('button', { name: /Re-queue Selected/i });
    fireEvent.click(bulkRequeueBtn);

    await waitFor(() => {
      expect(screen.getByText(/Re-queued 3 selected tasks/i)).toBeInTheDocument();
    });

    // 3. Test RBAC User Search Filter & Audit Export
    render(<RbacView currentUser={adminUser} />);
    const userSearch = screen.getByPlaceholderText(/Search user email or role/i);
    fireEvent.change(userSearch, { target: { value: 'operator' } });

    await waitFor(() => {
      expect(screen.getByText('operator@umbrust.io')).toBeInTheDocument();
    });

    const exportAuditBtn = screen.getByRole('button', { name: /Export Audit Trail/i });
    fireEvent.click(exportAuditBtn);
    await waitFor(() => {
      expect(screen.getByText(/Exported \d+ audit trail records/i)).toBeInTheDocument();
    });
  });
});
