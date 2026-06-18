import { useAuthStore } from "../stores/auth-store";

export function useAuth() {
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const isLoading = useAuthStore((s) => s.isLoading);
  const error = useAuthStore((s) => s.error);
  const login = useAuthStore((s) => s.login);
  const register = useAuthStore((s) => s.register);
  const lock = useAuthStore((s) => s.lock);
  const clearError = useAuthStore((s) => s.clearError);

  return { isAuthenticated, isLoading, error, login, register, lock, clearError };
}
