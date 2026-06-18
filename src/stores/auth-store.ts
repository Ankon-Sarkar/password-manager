import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";

interface AuthStore {
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
  login: (password: string) => Promise<void>;
  register: (password: string) => Promise<void>;
  lock: () => Promise<void>;
  clearError: () => void;
}

export const useAuthStore = create<AuthStore>((set) => ({
  isAuthenticated: false,
  isLoading: false,
  error: null,

  login: async (password: string) => {
    set({ isLoading: true, error: null });
    try {
      await invoke("login", { password });
      set({ isAuthenticated: true, isLoading: false });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  register: async (password: string) => {
    set({ isLoading: true, error: null });
    try {
      await invoke("register", { password });
      set({ isAuthenticated: true, isLoading: false });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  lock: async () => {
    await invoke("lock_vault");
    set({ isAuthenticated: false });
  },

  clearError: () => set({ error: null }),
}));
