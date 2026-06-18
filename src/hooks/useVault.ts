import { useVaultStore } from "../stores/vault-store";

export function useVault() {
  const entries = useVaultStore((s) => s.entries);
  const searchQuery = useVaultStore((s) => s.searchQuery);
  const isLoading = useVaultStore((s) => s.isLoading);
  const selectedEntry = useVaultStore((s) => s.selectedEntry);
  const isFormOpen = useVaultStore((s) => s.isFormOpen);
  const editingEntry = useVaultStore((s) => s.editingEntry);
  const loadEntries = useVaultStore((s) => s.loadEntries);
  const searchEntries = useVaultStore((s) => s.searchEntries);
  const addEntry = useVaultStore((s) => s.addEntry);
  const updateEntry = useVaultStore((s) => s.updateEntry);
  const deleteEntry = useVaultStore((s) => s.deleteEntry);
  const selectEntry = useVaultStore((s) => s.selectEntry);
  const openForm = useVaultStore((s) => s.openForm);
  const closeForm = useVaultStore((s) => s.closeForm);

  return {
    entries,
    searchQuery,
    isLoading,
    selectedEntry,
    isFormOpen,
    editingEntry,
    loadEntries,
    searchEntries,
    addEntry,
    updateEntry,
    deleteEntry,
    selectEntry,
    openForm,
    closeForm,
  };
}
