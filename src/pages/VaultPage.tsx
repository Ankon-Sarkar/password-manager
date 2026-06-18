import { useEffect, useState } from "react";
import { Plus, Copy, Eye, EyeOff, Trash2, Pencil } from "lucide-react";
import AppShell from "../components/layout/AppShell";
import EntryList from "../components/features/vault/EntryList";
import EntryForm from "../components/features/vault/EntryForm";
import Dialog from "../components/ui/Dialog";
import Button from "../components/ui/Button";
import { useVault } from "../hooks/useVault";
import { useAutoLock } from "../hooks/useAutoLock";
import { invoke } from "@tauri-apps/api/core";

export default function VaultPage() {
  const {
    entries,
    searchQuery,
    isLoading,
    selectedEntry,
    isFormOpen,
    editingEntry,
    loadEntries,
    searchEntries,
    selectEntry,
    openForm,
    deleteEntry,
  } = useVault();

  const [showPassword, setShowPassword] = useState(false);
  const [deleteConfirmId, setDeleteConfirmId] = useState<string | null>(null);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  useAutoLock();

  useEffect(() => {
    loadEntries();
  }, [loadEntries]);

  const handleCopy = async (password: string, id: string) => {
    try {
      await invoke("plugin:clipboard-manager|write_text", { text: password });
      setCopiedId(id);
      setTimeout(() => setCopiedId(null), 2000);
    } catch {
      // ignore
    }
  };

  const handleDelete = async () => {
    if (deleteConfirmId) {
      try {
        await deleteEntry(deleteConfirmId);
        setDeleteConfirmId(null);
      } catch (e) {
        console.error("Delete failed:", e);
        alert("Failed to delete entry: " + String(e));
      }
    }
  };

  return (
    <>
      <AppShell
        searchQuery={searchQuery}
        onSearchChange={searchEntries}
        sidebar={
          <div className="h-full flex flex-col">
            <div className="p-4 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between">
              <h2 className="font-semibold text-gray-900 dark:text-gray-100">
                Entries
              </h2>
              <button
                onClick={() => openForm()}
                className="p-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white transition-colors"
                title="Add entry"
              >
                <Plus className="h-4 w-4" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto">
              <EntryList
                entries={entries}
                selectedId={selectedEntry?.id ?? null}
                onSelect={selectEntry}
                isLoading={isLoading}
              />
            </div>
          </div>
        }
        detail={
          selectedEntry ? (
            <div className="p-6 max-w-2xl">
              <div className="flex items-center justify-between mb-6">
                <h2 className="text-xl font-semibold text-gray-900 dark:text-gray-100">
                  {selectedEntry.title}
                </h2>
                <div className="flex gap-2">
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => openForm(selectedEntry)}
                  >
                    <Pencil className="h-4 w-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => setDeleteConfirmId(selectedEntry.id)}
                  >
                    <Trash2 className="h-4 w-4 text-red-500" />
                  </Button>
                </div>
              </div>

              <div className="space-y-4">
                <div>
                  <label className="text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                    Username
                  </label>
                  <p className="mt-1 text-gray-900 dark:text-gray-100">
                    {selectedEntry.username}
                  </p>
                </div>

                <div>
                  <label className="text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                    Password
                  </label>
                  <div className="mt-1 flex items-center gap-2">
                    <span className="text-gray-900 dark:text-gray-100 font-mono">
                      {showPassword
                        ? selectedEntry.password
                        : "•".repeat(12)}
                    </span>
                    <button
                      onClick={() => setShowPassword(!showPassword)}
                      className="p-1 rounded hover:bg-gray-100 dark:hover:bg-gray-800 text-gray-500"
                    >
                      {showPassword ? (
                        <EyeOff className="h-4 w-4" />
                      ) : (
                        <Eye className="h-4 w-4" />
                      )}
                    </button>
                    <button
                      onClick={() =>
                        handleCopy(selectedEntry.password, selectedEntry.id)
                      }
                      className="p-1 rounded hover:bg-gray-100 dark:hover:bg-gray-800 text-gray-500"
                    >
                      <Copy className="h-4 w-4" />
                    </button>
                    {copiedId === selectedEntry.id && (
                      <span className="text-xs text-green-500">Copied!</span>
                    )}
                  </div>
                </div>

                {selectedEntry.url && (
                  <div>
                    <label className="text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                      URL
                    </label>
                    <p className="mt-1 text-blue-600 dark:text-blue-400">
                      {selectedEntry.url}
                    </p>
                  </div>
                )}

                {selectedEntry.notes && (
                  <div>
                    <label className="text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                      Notes
                    </label>
                    <p className="mt-1 text-gray-700 dark:text-gray-300 whitespace-pre-wrap">
                      {selectedEntry.notes}
                    </p>
                  </div>
                )}
              </div>
            </div>
          ) : (
            <div className="flex items-center justify-center h-full text-gray-500 dark:text-gray-400">
              Select an entry to view details
            </div>
          )
        }
      />

      {isFormOpen && <EntryForm entry={editingEntry} />}

      <Dialog
        isOpen={deleteConfirmId !== null}
        onClose={() => setDeleteConfirmId(null)}
        onConfirm={handleDelete}
        title="Delete Entry"
        confirmText="Delete"
        confirmVariant="danger"
      >
        Are you sure you want to delete this entry? This action cannot be
        undone.
      </Dialog>
    </>
  );
}
