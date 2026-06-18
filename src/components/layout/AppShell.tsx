import type { ReactNode } from "react";
import Header from "./Header";

interface AppShellProps {
  searchQuery: string;
  onSearchChange: (query: string) => void;
  sidebar: ReactNode;
  detail: ReactNode;
}

export default function AppShell({
  searchQuery,
  onSearchChange,
  sidebar,
  detail,
}: AppShellProps) {
  return (
    <div className="h-screen flex flex-col bg-gray-50 dark:bg-gray-950">
      <Header searchQuery={searchQuery} onSearchChange={onSearchChange} />
      <div className="flex flex-1 overflow-hidden">
        <div className="w-80 border-r border-gray-200 dark:border-gray-700 flex-shrink-0 bg-white dark:bg-gray-900">
          {sidebar}
        </div>
        <div className="flex-1 overflow-y-auto bg-gray-50 dark:bg-gray-950">
          {detail}
        </div>
      </div>
    </div>
  );
}
