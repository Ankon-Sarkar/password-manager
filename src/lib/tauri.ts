import { invoke } from "@tauri-apps/api/core";
import type { VaultEntry } from "../types/vault";

export async function register(password: string): Promise<void> {
  await invoke("register", { password });
}

export async function login(password: string): Promise<void> {
  await invoke("login", { password });
}

export async function lockVault(): Promise<void> {
  await invoke("lock_vault");
}

export async function listEntries(search?: string): Promise<VaultEntry[]> {
  return invoke("list_entries", { search: search || null });
}

export async function addEntry(entry: {
  title: string;
  username: string;
  password: string;
  url?: string;
  notes?: string;
}): Promise<VaultEntry> {
  return invoke("add_entry", {
    title: entry.title,
    username: entry.username,
    password: entry.password,
    url: entry.url || "",
    notes: entry.notes || "",
  });
}

export async function updateEntry(
  id: string,
  entry: Partial<VaultEntry>,
): Promise<VaultEntry> {
  return invoke("update_entry", {
    id,
    title: entry.title ?? null,
    username: entry.username ?? null,
    password: entry.password ?? null,
    url: entry.url ?? null,
    notes: entry.notes ?? null,
  });
}

export async function deleteEntry(id: string): Promise<void> {
  await invoke("delete_entry", { id });
}

export async function generatePassword(options?: {
  length?: number;
  useUppercase?: boolean;
  useLowercase?: boolean;
  useDigits?: boolean;
  useSymbols?: boolean;
}): Promise<string> {
  return invoke("generate_password", {
    length: options?.length ?? null,
    useUppercase: options?.useUppercase ?? null,
    useLowercase: options?.useLowercase ?? null,
    useDigits: options?.useDigits ?? null,
    useSymbols: options?.useSymbols ?? null,
  });
}
