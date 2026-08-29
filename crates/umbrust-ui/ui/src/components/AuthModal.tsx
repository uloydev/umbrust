import React from 'react';
import { Lock, Key, AlertCircle, RefreshCw, UserPlus } from 'lucide-react';
import { api } from '../api/client.ts';
import { UserAccount, UserRole } from '../types.ts';

interface AuthModalProps {
  isOpen: boolean;
  onSuccess: (user: UserAccount, token: string) => void;
  onClose?: () => void;
}

export function AuthModal({ isOpen, onSuccess, onClose }: AuthModalProps) {
  const [isRegister, setIsRegister] = React.useState(false);
  const [email, setEmail] = React.useState('admin@umbrust.io');
  const [password, setPassword] = React.useState('secretPassword123');
  const [loading, setLoading] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  if (!isOpen) return null;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);

    try {
      if (isRegister) {
        const res = await api.register(email, password);
        api.setToken(res.token);
        onSuccess(
          {
            id: res.user.id,
            email: res.user.email,
            role: (res.user.role.charAt(0).toUpperCase() + res.user.role.slice(1).toLowerCase()) as UserRole,
            auth_provider: 'Argon2id Secret',
            created_at: res.user.created_at,
            last_active: 'Just now',
          },
          res.token
        );
      } else {
        const res = await api.login(email, password);
        api.setToken(res.token);
        onSuccess(
          {
            id: res.user.id,
            email: res.user.email,
            role: (res.user.role.charAt(0).toUpperCase() + res.user.role.slice(1).toLowerCase()) as UserRole,
            auth_provider: 'Argon2id Secret',
            created_at: res.user.created_at,
            last_active: 'Just now',
          },
          res.token
        );
      }
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : 'Authentication failed';
      setError(msg);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="fixed inset-0 bg-black/80 flex items-center justify-center p-4 z-50">
      <div className="bg-[#1B2336] border border-[#475569] rounded-xl max-w-md w-full p-7 space-y-6 shadow-2xl font-mono text-xs">
        <div className="text-center space-y-2">
          <div className="w-12 h-12 rounded-full bg-[#22C55E]/10 border border-[#22C55E]/40 text-[#22C55E] flex items-center justify-center mx-auto text-xl">
            {isRegister ? <UserPlus className="w-6 h-6" /> : <Lock className="w-6 h-6" />}
          </div>
          <h2 className="text-base font-bold text-[#F8FAFC]">
            {isRegister ? 'Create Umbrust Operator Account' : 'Authenticate to Umbrust Studio'}
          </h2>
          <p className="text-[#94A3B8] font-sans text-xs">
            Direct production connection with Argon2id cryptographic hashing and JWT session tokens
          </p>
        </div>

        {error && (
          <div className="bg-red-950/40 border border-red-800/60 text-red-300 p-3 rounded flex items-center gap-2">
            <AlertCircle className="w-4 h-4 shrink-0" />
            <span>{error}</span>
          </div>
        )}

        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-[#94A3B8] mb-1.5 font-bold">EMAIL ADDRESS</label>
            <input
              type="email"
              required
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-3.5 py-2 text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              placeholder="admin@umbrust.io"
            />
          </div>

          <div>
            <label className="block text-[#94A3B8] mb-1.5 font-bold">PASSWORD</label>
            <input
              type="password"
              required
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="w-full bg-[#090D16] border border-[#475569]/60 rounded px-3.5 py-2 text-[#F8FAFC] focus:outline-none focus:border-[#22C55E]"
              placeholder="••••••••••••"
            />
          </div>

          <button
            type="submit"
            disabled={loading}
            className="w-full py-2.5 bg-[#22C55E] hover:bg-[#22C55E]/90 text-[#0F172A] rounded font-bold text-xs transition-colors flex items-center justify-center gap-2 cursor-pointer disabled:opacity-50"
          >
            {loading ? <RefreshCw className="w-4 h-4 animate-spin" /> : <Key className="w-4 h-4" />}
            {isRegister ? 'Register & Login' : 'Authenticate Session'}
          </button>
        </form>

        <div className="flex items-center justify-between border-t border-[#475569]/30 pt-4 text-[11px]">
          <button
            type="button"
            onClick={() => {
              setIsRegister(!isRegister);
              setError(null);
            }}
            className="text-blue-400 hover:underline cursor-pointer"
          >
            {isRegister ? 'Already have credentials? Log in' : "Don't have an account? Register"}
          </button>
          {onClose && (
            <button
              type="button"
              onClick={onClose}
              className="text-[#94A3B8] hover:text-[#F8FAFC] cursor-pointer"
            >
              Cancel
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
