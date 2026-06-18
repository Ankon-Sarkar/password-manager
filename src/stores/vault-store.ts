import { create } from "zustand";
import type { VaultEntry } from "../types/vault";
import * as api from "../lib/tauri";

export interface AddEntryInput {
  title: string;
  username: string;
  password: string;
  url?: string;
  notes?: string;
}

interface VaultStore {
  entries: VaultEntry[];
  searchQuery: string;
  isLoading: boolean;
  selectedEntry: VaultEntry | null;
  isFormOpen: boolean;
  editingEntry: VaultEntry | null;

  loadEntries: () => Promise<void>;
  searchEntries: (query: string) => Promise<void>;
  addEntry: (entry: AddEntryInput) => Promise<void>;
  updateEntry: (id: string, entry: Partial<VaultEntry>) => Promise<void>;
  deleteEntry: (id: string) => Promise<void>;
  selectEntry: (entry: VaultEntry | null) => void;
  openForm: (entry?: VaultEntry) => void;
  closeForm: () => void;
}

export const useVaultStore = create<VaultStore>((set, get) => ({
  entries: [],
  searchQuery: "",
  isLoading: false,
  selectedEntry: null,
  isFormOpen: false,
  editingEntry: null,

  loadEntries: async () => {
    set({ isLoading: true });
    try {
      const entries = await api.listEntries();
      set({ entries, isLoading: false });
    } catch {
      set({ isLoading: false });
    }
  },

  searchEntries: async (query: string) => {
    set({ searchQuery: query, isLoading: true });
    try {
      const entries = await api.listEntries(query || undefined);
      set({ entries, isLoading: false });
    } catch {
      set({ isLoading: false });
    }
  },

  addEntry: async (entry: AddEntryInput) => {
    await api.addEntry(entry);
    try {
      const entries = await api.listEntries(get().searchQuery || undefined);
      set({ entries, isFormOpen: false });
    } catch {
      set({ isFormOpen: false });
    }
  },

  updateEntry: async (id: string, entry: Partial<VaultEntry>) => {
    await api.updateEntry(id, entry);
    try {
      const entries = await api.listEntries(get().searchQuery || undefined);
      set({ entries, isFormOpen: false, selectedEntry: null });
    } catch {
      set({ isFormOpen: false, selectedEntry: null });
    }
  },

  deleteEntry: async (id: string) => {
    await api.deleteEntry(id);
    try {
      const entries = await api.listEntries(get().searchQuery || undefined);
      set({ entries, selectedEntry: null });
    } catch {
      set({ selectedEntry: null });
    }
  },

  selectEntry: (entry: VaultEntry | null) => {
    set({ selectedEntry: entry });
  },

  openForm: (entry?: VaultEntry) => {
    set({ isFormOpen: true, editingEntry: entry || null });
  },

  closeForm: () => {
    set({ isFormOpen: false, editingEntry: null });
  },
}));
