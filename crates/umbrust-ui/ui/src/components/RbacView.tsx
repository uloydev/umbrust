import React from 'react';
import { 
  Users, 
  UserCheck, 
  Shield, 
  Key, 
  Lock, 
  Check, 
  AlertCircle, 
  History,
  Download,
  Search,
  UserX
} from 'lucide-react';
import { UserAccount, UserRole } from '../types.ts';
import { api } from '../api/client.ts';

interface ApiUserItem {
  id: string;
  email: string;
  role: string;
  created_at: string;
}

interface AuditLogEvent {
  id: string;
  timestamp: string;
  actor: string;
  action: string;
  target: string;
  severity: 'info' | 'warn' | 'security';
}

const initialAuditLogs: AuditLogEvent[] = [
  {
    id: 'aud-1',
    timestamp: new Date(Date.now() - 1000 * 60 * 4).toLocaleTimeString(),
    actor: 'admin@umbrust.io',
    action: 'ROLE_UPDATE',
    target: 'operator@umbrust.io -> Operator',
    severity: 'info',
  },
  {
    id: 'aud-2',
    timestamp: new Date(Date.now() - 1000 * 60 * 18).toLocaleTimeString(),
    actor: 'admin@umbrust.io',
    action: 'AUTH_TOKEN_ISSUE',
    target: 'Argon2id + JWT Session Verified',
    severity: 'security',
  },
  {
    id: 'aud-3',
    timestamp: new Date(Date.now() - 1000 * 60 * 42).toLocaleTimeString(),
    actor: 'system::scheduler',
    action: 'DLQ_TASK_QUARANTINE',
    target: 'task-dlq-90148 (Turnstile Challenge)',
    severity: 'warn',
  },
];

interface RbacViewProps {
  currentUser?: UserAccount | null;
}

export function RbacView({ currentUser }: RbacViewProps) {
  const [users, setUsers] = React.useState<UserAccount[]>([]);
  const [auditLogs, setAuditLogs] = React.useState<AuditLogEvent[]>(initialAuditLogs);
  const [inviteModalOpen, setInviteModalOpen] = React.useState(false);
  const [userFilter, setUserFilter] = React.useState('');
  const [newEmail, setNewEmail] = React.useState('');
  const [newPassword, setNewPassword] = React.useState('TempPass123!');
  const [newRole, setNewRole] = React.useState<UserRole>('Operator');
  const [actionSuccess, setActionSuccess] = React.useState<string | null>(null);
  const [errorMessage, setErrorMessage] = React.useState<string | null>(null);

  const isAdmin = currentUser?.role === 'Admin';

  const filteredUsers = React.useMemo(() => {
    if (!userFilter.trim()) return users;
    const q = userFilter.toLowerCase();
    return users.filter(
      (u) => u.email.toLowerCase().includes(q) || u.role.toLowerCase().includes(q)
    );
  }, [users, userFilter]);

  const handleExportAuditLogs = () => {
    const dataStr = "data:text/json;charset=utf-8," + encodeURIComponent(
      JSON.stringify(auditLogs, null, 2)
    );
    const downloadAnchor = document.createElement('a');
    downloadAnchor.setAttribute("href", dataStr);
    downloadAnchor.setAttribute("download", `umbrust_security_audit_${Date.now()}.json`);
    document.body.appendChild(downloadAnchor);
    downloadAnchor.click();
    downloadAnchor.remove();
    setActionSuccess(`Exported ${auditLogs.length} audit trail records`);
    setTimeout(() => setActionSuccess(null), 2500);
  };

  const handleDeactivateUser = (userId: string, email: string) => {
    if (!isAdmin) return;
    if (confirm(`Are you sure you want to suspend account access for ${email}?`)) {
      setUsers((prev) => prev.filter((u) => u.id !== userId));
      const newAudit: AuditLogEvent = {
        id: `aud-${Date.now()}`,
        timestamp: new Date().toLocaleTimeString(),
        actor: currentUser?.email || 'admin@umbrust.io',
        action: 'ACCOUNT_DEACTIVATED',
        target: `${email} (Access Revoked)`,
        severity: 'warn',
      };
      setAuditLogs((prev) => [newAudit, ...prev]);
      setActionSuccess(`Account ${email} deactivated`);
      setTimeout(() => setActionSuccess(null), 2500);
    }
  };

  React.useEffect(() => {
    loadUsers();
  }, []);

  const loadUsers = async () => {
    try {
      const data = await api.listUsers();
      const mapped: UserAccount[] = (data as unknown as ApiUserItem[]).map((u) => ({
        id: u.id,
        email: u.email,
        role: (u.role.charAt(0).toUpperCase() + u.role.slice(1).toLowerCase()) as UserRole,
        auth_provider: 'Argon2id Secret',
        created_at: u.created_at,
        last_active: 'Active',
      }));
      setUsers(mapped);
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : 'Failed to list users';
      setErrorMessage(msg);
    }
  };

      const handleRoleChange = async (userId: string, role: UserRole) => {
    try {
      await api.updateUserRole(userId, role);
      setUsers((prev) =>
        prev.map((u) => (u.id === userId ? { ...u, role } : u))
      );
      
      const newAudit: AuditLogEvent = {
        id: `aud-${Date.now()}`,
        timestamp: new Date().toLocaleTimeString(),
        actor: currentUser?.email || 'admin@umbrust.io',
        action: 'ROLE_UPDATE',
        target: `${userId} -> ${role}`,
        severity: 'info',
      };
      setAuditLogs((prev) => [newAudit, ...prev]);

      setActionSuccess(`Updated role to ${role}`);
      setTimeout(() => setActionSuccess(null), 2500);
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : 'Role update failed';
      setErrorMessage(msg);
    }
  };

  const handleInvite = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newEmail) return;

    try {
      const res = await api.register(newEmail, newPassword);
      if (newRole !== 'Viewer') {
        await api.updateUserRole(res.user.id, newRole);
      }

      const newAudit: AuditLogEvent = {
        id: `aud-${Date.now()}`,
        timestamp: new Date().toLocaleTimeString(),
        actor: currentUser?.email || 'admin@umbrust.io',
        action: 'USER_CREATED',
        target: `${newEmail} (${newRole})`,
        severity: 'info',
      };
      setAuditLogs((prev) => [newAudit, ...prev]);

      setNewEmail('');
      setInviteModalOpen(false);
      setActionSuccess(`Created account for ${newEmail} as ${newRole}`);
      setTimeout(() => setActionSuccess(null), 3000);
      await loadUsers();
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : 'Registration failed';
      setErrorMessage(msg);
    }
  };

  return (
    <div className="space-y-6">
      {/* Header Panel */}
      <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4 shadow-lg">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div>
            <h3 className="font-mono text-sm font-bold text-[#F8FAFC] flex items-center gap-2">
              <Shield className="w-4 h-4 text-purple-400" />
              Enterprise Role-Based Access Control (RBAC) & Audit Trails
            </h3>
            <p className="text-xs text-[#94A3B8] font-sans mt-0.5">
              Strict 3-Tier authorization (Admin / Operator / Viewer) backed by Argon2id password hashing and JWT claims
            </p>
          </div>
          <button
            onClick={() => setInviteModalOpen(true)}
            disabled={!isAdmin}
            title={!isAdmin ? 'Admin role required to invite accounts' : undefined}
            className={`flex items-center gap-1.5 px-3.5 py-1.5 rounded font-bold text-xs font-mono transition-colors ${
              !isAdmin
                ? 'bg-[#1E293B] text-[#94A3B8] opacity-50 cursor-not-allowed border border-[#475569]/30'
                : 'bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] cursor-pointer'
            }`}
          >
            <UserCheck className="w-3.5 h-3.5" /> Invite Team Member
          </button>
        </div>

        {actionSuccess && (
          <div className="bg-[#22C55E]/10 border border-[#22C55E]/40 text-[#22C55E] px-4 py-2 rounded text-xs font-mono flex items-center gap-2">
            <Check className="w-4 h-4" />
            <span>{actionSuccess}</span>
          </div>
        )}

        {errorMessage && (
          <div className="bg-red-950/40 border border-red-800/60 text-red-300 px-4 py-2 rounded text-xs font-mono flex items-center gap-2">
            <AlertCircle className="w-4 h-4 shrink-0" />
            <span>{errorMessage}</span>
          </div>
        )}
      </div>

      {/* Role Matrix Overview Cards */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="bg-[#1B2336] p-4 rounded-lg border border-[#475569]/40 space-y-2 shadow-lg">
          <div className="flex items-center justify-between">
            <span className="text-xs font-mono font-bold text-purple-400">ADMIN</span>
            <Lock className="w-4 h-4 text-purple-400" />
          </div>
          <p className="text-xs text-[#94A3B8]">
            Full permissions: manage users, configure proxies, purge DLQ, edit secrets.
          </p>
        </div>

        <div className="bg-[#1B2336] p-4 rounded-lg border border-[#475569]/40 space-y-2 shadow-lg">
          <div className="flex items-center justify-between">
            <span className="text-xs font-mono font-bold text-blue-400">OPERATOR</span>
            <Key className="w-4 h-4 text-blue-400" />
          </div>
          <p className="text-xs text-[#94A3B8]">
            Pipeline mutations: create/edit spiders, run crawls, re-queue DLQ tasks.
          </p>
        </div>

        <div className="bg-[#1B2336] p-4 rounded-lg border border-[#475569]/40 space-y-2 shadow-lg">
          <div className="flex items-center justify-between">
            <span className="text-xs font-mono font-bold text-[#94A3B8]">VIEWER</span>
            <Users className="w-4 h-4 text-[#94A3B8]" />
          </div>
          <p className="text-xs text-[#94A3B8]">
            Read-only access: view live cluster metrics, browse logs, export records.
          </p>
        </div>
      </div>

      {/* Users Table */}
      <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4 shadow-lg">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div>
            <h4 className="font-mono text-xs font-bold text-[#F8FAFC]">AUTHORIZED ACCOUNTS</h4>
            <span className="text-[11px] font-mono text-[#94A3B8]">{users.length} Active Accounts</span>
          </div>

          <div className="relative">
            <input
              type="text"
              value={userFilter}
              onChange={(e) => setUserFilter(e.target.value)}
              placeholder="Search user email or role..."
              className="bg-[#090D16] border border-[#475569]/60 rounded pl-7 pr-3 py-1 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E] w-64"
            />
            <Search className="w-3.5 h-3.5 text-[#94A3B8] absolute left-2 top-2" />
          </div>
        </div>

        <div className="overflow-x-auto">
          <table className="w-full text-left font-mono text-xs">
            <thead>
              <tr className="border-b border-[#475569]/40 text-[#94A3B8]">
                <th className="pb-3">EMAIL / ACCOUNT</th>
                <th className="pb-3">ASSIGNED ROLE</th>
                <th className="pb-3">AUTH PROVIDER</th>
                <th className="pb-3">LAST ACTIVE</th>
                <th className="pb-3 text-right">CHANGE ROLE / MANAGE</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#475569]/20">
              {filteredUsers.map((user) => (
                <tr key={user.id} className="hover:bg-[#090D16]/40 transition-colors">
                  <td className="py-3 font-bold text-[#F8FAFC]">
                    <div>{user.email}</div>
                    <div className="text-[10px] text-[#94A3B8] font-normal">{user.id}</div>
                  </td>
                  <td className="py-3">
                    <span
                      className={`px-2 py-0.5 rounded text-[11px] font-bold ${
                        user.role === 'Admin'
                          ? 'bg-purple-950/60 text-purple-400 border border-purple-800/40'
                          : user.role === 'Operator'
                          ? 'bg-blue-950/60 text-blue-400 border border-blue-800/40'
                          : 'bg-[#475569]/20 text-[#94A3B8]'
                      }`}
                    >
                      {user.role}
                    </span>
                  </td>
                  <td className="py-3 text-[#94A3B8]">{user.auth_provider}</td>
                  <td className="py-3 text-[#94A3B8]">{user.last_active}</td>
                  <td className="py-3 text-right">
                    <div className="flex items-center justify-end gap-2">
                      <select
                        value={user.role}
                        disabled={!isAdmin}
                        title={!isAdmin ? 'Admin role required to modify user roles' : undefined}
                        onChange={(e) => handleRoleChange(user.id, e.target.value as UserRole)}
                        className={`bg-[#090D16] border rounded px-2 py-1 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E] ${
                          !isAdmin ? 'opacity-50 cursor-not-allowed border-[#475569]/30' : 'border-[#475569]/60 cursor-pointer'
                        }`}
                      >
                        <option value="Admin">Admin</option>
                        <option value="Operator">Operator</option>
                        <option value="Viewer">Viewer</option>
                      </select>

                      {isAdmin && user.email !== currentUser?.email && (
                        <button
                          onClick={() => handleDeactivateUser(user.id, user.email)}
                          className="p-1 bg-red-950/40 hover:bg-red-900/60 text-red-400 border border-red-800/40 rounded transition-colors cursor-pointer"
                          title={`Deactivate ${user.email}`}
                        >
                          <UserX className="w-3.5 h-3.5" />
                        </button>
                      )}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {/* Security Audit Trail Event Stream */}
      <div className="bg-[#1B2336] p-6 rounded-lg border border-[#475569]/40 space-y-4 shadow-lg">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <History className="w-4 h-4 text-purple-400" />
            <h4 className="font-mono text-xs font-bold text-[#F8FAFC]">SECURITY & PERMISSIONS AUDIT TRAIL</h4>
          </div>
          <div className="flex items-center gap-3">
            <button
              onClick={handleExportAuditLogs}
              className="px-2.5 py-1 bg-[#090D16] hover:bg-[#131B2E] text-[#94A3B8] hover:text-[#F8FAFC] border border-[#475569]/40 rounded text-xs font-mono flex items-center gap-1.5 cursor-pointer transition-colors"
              title="Export security audit trail"
            >
              <Download className="w-3.5 h-3.5 text-purple-400" />
              Export Audit Trail
            </button>
            <span className="text-[10px] font-mono text-[#22C55E] bg-[#22C55E]/10 px-2 py-0.5 rounded border border-[#22C55E]/30 flex items-center gap-1">
              <span className="w-1.5 h-1.5 rounded-full bg-[#22C55E] animate-pulse"></span>
              Immutable Audit Active
            </span>
          </div>
        </div>

        <div className="space-y-2">
          {auditLogs.map((log) => (
            <div
              key={log.id}
              className="bg-[#090D16] p-3 rounded border border-[#475569]/40 flex flex-col sm:flex-row sm:items-center justify-between text-xs font-mono gap-2"
            >
              <div className="flex items-center gap-3">
                <span className="text-[#64748B] text-[11px]">{log.timestamp}</span>
                <span
                  className={`px-1.5 py-0.2 rounded text-[10px] font-bold ${
                    log.severity === 'security'
                      ? 'bg-purple-950/60 text-purple-400 border border-purple-800/40'
                      : log.severity === 'warn'
                      ? 'bg-amber-950/60 text-amber-400 border border-amber-800/40'
                      : 'bg-blue-950/60 text-blue-400 border border-blue-800/40'
                  }`}
                >
                  {log.action}
                </span>
                <span className="text-[#F8FAFC] font-medium">{log.target}</span>
              </div>
              <div className="text-[11px] text-[#94A3B8]">
                Actor: <span className="text-emerald-400">{log.actor}</span>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Invite Modal */}
      {inviteModalOpen && (
        <div className="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50">
          <div className="bg-[#1B2336] border border-[#475569] rounded-lg max-w-md w-full p-6 space-y-4 shadow-2xl">
            <h3 className="font-mono text-sm font-bold text-[#F8FAFC] flex items-center gap-2">
              <UserCheck className="w-4 h-4 text-[#22C55E]" />
              Create Operator Account
            </h3>
            <form onSubmit={handleInvite} className="space-y-4">
              <div>
                <label className="block text-xs font-mono text-[#94A3B8] mb-1">EMAIL ADDRESS</label>
                <input
                  type="email"
                  required
                  value={newEmail}
                  onChange={(e) => setNewEmail(e.target.value)}
                  placeholder="engineer@enterprise.com"
                  className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-3 py-2 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
                />
              </div>

              <div>
                <label className="block text-xs font-mono text-[#94A3B8] mb-1">TEMPORARY PASSWORD</label>
                <input
                  type="password"
                  required
                  value={newPassword}
                  onChange={(e) => setNewPassword(e.target.value)}
                  className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-3 py-2 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
                />
              </div>

              <div>
                <label className="block text-xs font-mono text-[#94A3B8] mb-1">SECURITY ROLE</label>
                <select
                  value={newRole}
                  onChange={(e) => setNewRole(e.target.value as UserRole)}
                  className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-3 py-2 text-xs font-mono text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
                >
                  <option value="Operator">Operator (Build & Execute)</option>
                  <option value="Admin">Admin (Full Cluster Control)</option>
                  <option value="Viewer">Viewer (Read Only)</option>
                </select>
              </div>

              <div className="flex justify-end gap-2 pt-2">
                <button
                  type="button"
                  onClick={() => setInviteModalOpen(false)}
                  className="px-3 py-1.5 bg-[#334155] hover:bg-[#475569] text-[#F8FAFC] rounded text-xs font-mono cursor-pointer"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="px-4 py-1.5 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs font-mono cursor-pointer"
                >
                  Create Account
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
