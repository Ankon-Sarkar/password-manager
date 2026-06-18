import { useState, useEffect } from "react";
import type { VaultEntry } from "../../../types/vault";
import { useVault } from "../../../hooks/useVault";
import { generatePassword } from "../../../lib/tauri";
import Button from "../../ui/Button";
import Input from "../../ui/Input";
import Dialog from "../../ui/Dialog";
import { Eye, EyeOff, Wand2 } from "lucide-react";

interface EntryFormProps {
  entry: VaultEntry | null;
}

export default function EntryForm({ entry }: EntryFormProps) {
  const { addEntry, updateEntry, closeForm } = useVault();
  const [title, setTitle] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [url, setUrl] = useState("");
  const [notes, setNotes] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (entry) {
      setTitle(entry.title);
      setUsername(entry.username);
      setPassword(entry.password);
      setUrl(entry.url);
      setNotes(entry.notes);
    }
  }, [entry]);

  const handleGenerate = async () => {
    try {
      const pw = await generatePassword();
      setPassword(pw);
    } catch {
      // ignore
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!title.trim() || !username.trim() || !password.trim()) {
      setError("Title, username, and password are required");
      return;
    }

    setIsSaving(true);
    try {
      if (entry) {
        await updateEntry(entry.id, { title, username, password, url, notes });
      } else {
        await addEntry({ title, username, password, url, notes });
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Dialog
      isOpen={true}
      onClose={closeForm}
      title={entry ? "Edit Entry" : "Add Entry"}
    >
      <form onSubmit={handleSubmit} className="space-y-4">
        <Input
          label="Title"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          placeholder="e.g. Netflix"
          autoFocus
        />

        <Input
          label="Username"
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          placeholder="e.g. user@email.com"
        />

        <div className="space-y-1">
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
            Password
          </label>
          <div className="relative">
            <input
              type={showPassword ? "text" : "password"}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="w-full rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-800 px-4 py-2 pr-20 text-gray-900 dark:text-gray-100 outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-colors"
              placeholder="Password"
            />
            <div className="absolute right-2 top-1/2 -translate-y-1/2 flex gap-1">
              <button
                type="button"
                onClick={() => setShowPassword(!showPassword)}
                className="p-1.5 rounded hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-500"
              >
                {showPassword ? (
                  <EyeOff className="h-4 w-4" />
                ) : (
                  <Eye className="h-4 w-4" />
                )}
              </button>
              <button
                type="button"
                onClick={handleGenerate}
                className="p-1.5 rounded hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-500"
                title="Generate password"
              >
                <Wand2 className="h-4 w-4" />
              </button>
            </div>
          </div>
        </div>

        <Input
          label="URL"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder="https://example.com"
        />

        <div className="space-y-1">
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
            Notes
          </label>
          <textarea
            value={notes}
            onChange={(e) => setNotes(e.target.value)}
            rows={3}
            className="w-full rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-800 px-4 py-2 text-gray-900 dark:text-gray-100 outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-colors resize-none"
            placeholder="Optional notes..."
          />
        </div>

        {error && <p className="text-red-500 text-sm">{error}</p>}

        <div className="flex justify-end gap-3 pt-2">
          <Button type="button" variant="secondary" onClick={closeForm}>
            Cancel
          </Button>
          <Button type="submit" isLoading={isSaving}>
            {entry ? "Save Changes" : "Add Entry"}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
