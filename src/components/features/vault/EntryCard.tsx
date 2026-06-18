import type { VaultEntry } from "../../../types/vault";
import { Globe } from "lucide-react";

interface EntryCardProps {
  entry: VaultEntry;
  isSelected: boolean;
  onClick: () => void;
}

export default function EntryCard({ entry, isSelected, onClick }: EntryCardProps) {
  return (
    <button
      onClick={onClick}
      className={`w-full text-left px-4 py-3 border-b border-gray-100 dark:border-gray-800 transition-colors ${
        isSelected
          ? "bg-blue-50 dark:bg-blue-900/20 border-l-2 border-l-blue-500"
          : "hover:bg-gray-50 dark:hover:bg-gray-800/50"
      }`}
    >
      <div className="font-medium text-gray-900 dark:text-gray-100 truncate">
        {entry.title}
      </div>
      <div className="flex items-center gap-1 mt-0.5">
        {entry.url && (
          <Globe className="h-3 w-3 text-gray-400 flex-shrink-0" />
        )}
        <span className="text-sm text-gray-500 dark:text-gray-400 truncate">
          {entry.username}
        </span>
      </div>
    </button>
  );
}
