import { 
  TelemetryState, 
  SpiderItem, 
  SpiderRunItem, 
  DomInspectionResult, 
  UserAccount, 
  UserRole
} from '../types.ts';

const API_BASE = '/api/v1';

export interface AuthResponse {
  token: string;
  user: {
    id: string;
    email: string;
    role: string;
    created_at: string;
  };
}

class ApiClient {
  private token: string | null = null;

  constructor() {
    this.token = localStorage.getItem('umbrust_jwt_token');
  }

  setToken(token: string | null) {
    this.token = token;
    if (token) {
      localStorage.setItem('umbrust_jwt_token', token);
    } else {
      localStorage.removeItem('umbrust_jwt_token');
    }
  }

  getToken(): string | null {
    return this.token;
  }

  private async request<T>(endpoint: string, options: RequestInit = {}): Promise<T> {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json',
      ...(options.headers as Record<string, string>),
    };

    if (this.token) {
      headers['Authorization'] = `Bearer ${this.token}`;
    }

    const response = await fetch(`${API_BASE}${endpoint}`, {
      ...options,
      headers,
    });

    if (!response.ok) {
      const errorBody = await response.json().catch(() => ({}));
      throw new Error(errorBody.message || `HTTP Error ${response.status}: ${response.statusText}`);
    }

    return (await response.json()) as T;
  }

  // --- Real API Methods (Zero Mocking in Production Mode) ---
  async login(email: string, password: string): Promise<AuthResponse> {
    return this.request<AuthResponse>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    });
  }

  async register(email: string, password: string): Promise<AuthResponse> {
    return this.request<AuthResponse>('/auth/register', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    });
  }

  async getMe(): Promise<{ id: string; email: string; role: UserRole }> {
    return this.request<{ id: string; email: string; role: UserRole }>('/auth/me');
  }

  async getClusterOverview(): Promise<TelemetryState> {
    return this.request<TelemetryState>('/cluster/overview');
  }

  async listSpiders(): Promise<SpiderItem[]> {
    return this.request<SpiderItem[]>('/spiders');
  }

  async createSpider(name: string, config_yaml: string): Promise<SpiderItem> {
    return this.request<SpiderItem>('/spiders', {
      method: 'POST',
      body: JSON.stringify({ name, config_yaml }),
    });
  }

  async startSpider(id: string): Promise<{ status: string; run_id: string; spider_id: string }> {
    return this.request<{ status: string; run_id: string; spider_id: string }>(`/spiders/${id}/start`, {
      method: 'POST',
    });
  }

  async listSpiderRuns(id?: string): Promise<SpiderRunItem[]> {
    return this.request<SpiderRunItem[]>(id ? `/spiders/${id}/runs` : '/spiders/runs');
  }

  async inspectDom(url: string, js_render: boolean = false): Promise<DomInspectionResult> {
    return this.request<DomInspectionResult>('/inspect/dom', {
      method: 'POST',
      body: JSON.stringify({ url, js_render }),
    });
  }

  async listUsers(): Promise<UserAccount[]> {
    return this.request<UserAccount[]>('/users');
  }

  async updateUserRole(id: string, role: UserRole): Promise<{ updated: boolean }> {
    return this.request<{ updated: boolean }>(`/users/${id}/role`, {
      method: 'PUT',
      body: JSON.stringify({ role }),
    });
  }
}

export const api = new ApiClient();
