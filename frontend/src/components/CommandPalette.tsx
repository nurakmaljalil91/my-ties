import { useNavigate } from "@tanstack/react-router";
import {
  Database,
  GitFork,
  Network,
  Plus,
  Route,
  Search,
  Share2,
  Users,
  X,
} from "lucide-react";
import { useEffect, useState } from "react";
import { usePeopleList } from "@/api/people";
import { PersonAvatar } from "@/components/PersonAvatar";
import { formatLifespan, getFullName } from "@/lib/person";

interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  onOpenCreatePerson: () => void;
  onOpenDataModal: () => void;
  onOpenShareModal: () => void;
}

export function CommandPalette({
  open,
  onClose,
  onOpenCreatePerson,
  onOpenDataModal,
  onOpenShareModal,
}: CommandPaletteProps) {
  const navigate = useNavigate();
  const [query, setQuery] = useState("");
  const { data, isLoading } = usePeopleList({ q: query, limit: 12 }, open);

  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        if (open) {
          onClose();
        }
      } else if (e.key === "Escape" && open) {
        onClose();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  const people = data?.items ?? [];

  function selectPerson(personId: string) {
    setQuery("");
    onClose();
    void navigate({
      to: "/tree",
      search: { rootPersonId: personId, selectedPersonId: personId },
    });
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/40 px-4 pt-[12vh] backdrop-blur-[1px]"
      onClick={onClose}
      role="dialog"
      aria-modal="true"
      aria-label="Command palette"
    >
      <div
        className="w-full max-w-lg overflow-hidden rounded-xl border border-border bg-card shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2 border-b border-border px-4 py-3">
          <Search className="h-4 w-4 text-muted-foreground" />
          <input
            type="text"
            autoFocus
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Jump to a person or run a command..."
            className="flex-1 bg-transparent text-sm text-foreground placeholder:text-muted-foreground focus:outline-none"
          />
          <button
            type="button"
            onClick={onClose}
            className="rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
            aria-label="Close search"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="max-h-96 overflow-y-auto p-2">
          <div className="px-2 py-1 text-[11px] font-semibold uppercase tracking-wide text-muted-foreground">
            People {data ? `(${data.total})` : ""}
          </div>
          {isLoading ? (
            <p className="px-3 py-4 text-center text-xs text-muted-foreground">
              Searching...
            </p>
          ) : people.length === 0 ? (
            <p className="px-3 py-4 text-center text-xs text-muted-foreground">
              No people match &ldquo;{query}&rdquo;.
            </p>
          ) : (
            <div className="space-y-0.5">
              {people.map((person) => (
                <button
                  key={person.id}
                  type="button"
                  onClick={() => selectPerson(person.id)}
                  className="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <PersonAvatar
                      key={person.avatar_url ?? person.id}
                      person={person}
                      size="sm"
                      className="ring-0"
                    />
                    <span className="truncate font-medium">
                      {getFullName(person)}
                    </span>
                    {person.is_self && (
                      <span className="rounded-full bg-primary/15 px-1.5 py-0.5 text-[10px] font-medium text-primary">
                        You
                      </span>
                    )}
                  </div>
                  <span className="text-xs text-muted-foreground">
                    {formatLifespan(person) ?? person.location ?? ""}
                  </span>
                </button>
              ))}
            </div>
          )}

          <div className="mt-2 border-t border-border pt-2">
            <div className="px-2 py-1 text-[11px] font-semibold uppercase tracking-wide text-muted-foreground">
              Quick Actions
            </div>
            <button
              type="button"
              onClick={() => {
                onClose();
                onOpenCreatePerson();
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <Plus className="h-4 w-4" />
              Add new person
            </button>
            <button
              type="button"
              onClick={() => {
                onClose();
                void navigate({ to: "/tree", search: {} });
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <GitFork className="h-4 w-4" />
              Go to Family Tree
            </button>
            <button
              type="button"
              onClick={() => {
                onClose();
                void navigate({ to: "/web", search: {} });
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <Network className="h-4 w-4" />
              Switch to Social Web
            </button>
            <button
              type="button"
              onClick={() => {
                onClose();
                void navigate({ to: "/web", search: { pathOpen: true } });
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <Route className="h-4 w-4" />
              Find connection path
            </button>
            <button
              type="button"
              onClick={() => {
                onClose();
                void navigate({ to: "/people", search: {} });
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <Users className="h-4 w-4" />
              Go to Directory
            </button>
            <button
              type="button"
              onClick={() => {
                onClose();
                onOpenShareModal();
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <Share2 className="h-4 w-4" />
              Share branch or circle
            </button>
            <button
              type="button"
              onClick={() => {
                onClose();
                onOpenDataModal();
              }}
              className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm hover:bg-accent hover:text-accent-foreground cursor-pointer"
            >
              <Database className="h-4 w-4" />
              Backup &amp; Import (JSON / GEDCOM)
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
