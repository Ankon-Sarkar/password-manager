import type { VaultEntry } from "../../../types/vault";
import EntryCard from "./EntryCard";

interface EntryListProps {
  entries: VaultEntry[];
  selectedId: string | null;
  onSelect: (entry: VaultEntry) => void;
  isLoading: boolean;
}

export default function EntryList({
  entries,
  selectedId,
  onSelect,
  isLoading,
}: EntryListProps) {
  if (isLoading) {
    return (
      <div className="p-4 text-center text-gray-500 dark:text-gray-400 text-sm">
        Loading...
      </div>
    );
  }

  if (entries.length === 0) {
    return (
      <div className="p-4 text-center text-gray-500 dark:text-gray-400 text-sm">
        No entries yet. Click + to add one.
      </div>
    );
  }

  return (
    <div className="overflow-y-auto h-full">
      {entries.map((entry) => (
        <EntryCard
          key={entry.id}
          entry={entry}
          isSelected={selectedId === entry.id}
          onClick={() => onSelect(entry)}
        />
      ))}
    </div>
  );
}
