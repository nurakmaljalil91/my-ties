import { Link, useNavigate } from "@tanstack/react-router";
import {
  Database,
  GitFork,
  LogOut,
  Network,
  Plus,
  Search,
  Share2,
  Users,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useCurrentUser, useLogout } from "@/api/auth";
import { CommandPalette } from "@/components/CommandPalette";
import { Button } from "@/components/ui/button";
import { DataPortabilityModal } from "@/features/data/DataPortabilityModal";
import { CreatePersonModal } from "@/features/directory/CreatePersonModal";
import { ShareModal } from "@/features/shares/ShareModal";

interface WorkspaceLayoutProps {
  children: ReactNode;
}

export function WorkspaceLayout({ children }: WorkspaceLayoutProps) {
  const { data: user, isLoading } = useCurrentUser();
  const logout = useLogout();
  const navigate = useNavigate();
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [createOpen, setCreateOpen] = useState(false);
  const [dataModalOpen, setDataModalOpen] = useState(false);
  const [shareModalOpen, setShareModalOpen] = useState(false);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((prev) => !prev);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  if (isLoading) {
    return (
      <div className="flex min-h-screen items-center justify-center text-sm text-muted-foreground">
        Loading workspace...
      </div>
    );
  }

  if (!user) {
    void navigate({ to: "/login" });
    return null;
  }

  return (
    <div className="flex min-h-screen flex-col">
      <header className="sticky top-0 z-20 flex h-14 items-center justify-between border-b border-border bg-card/90 px-4 backdrop-blur">
        <div className="flex items-center gap-5">
          <Link
            to="/tree"
            search={{}}
            className="flex items-center gap-2 font-semibold tracking-tight text-foreground"
          >
            <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
              <Network className="h-4 w-4" />
            </span>
            <span>My Ties</span>
          </Link>

          <nav className="flex items-center gap-1" aria-label="Workspace views">
            <Link
              to="/tree"
              search={{}}
              className="inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground [&.active]:bg-accent [&.active]:text-accent-foreground"
            >
              <GitFork className="h-4 w-4" />
              Family Tree
            </Link>
            <Link
              to="/web"
              search={{}}
              className="inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground [&.active]:bg-accent [&.active]:text-accent-foreground"
            >
              <Network className="h-4 w-4" />
              Social Web
            </Link>
            <Link
              to="/people"
              search={{}}
              className="inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground [&.active]:bg-accent [&.active]:text-accent-foreground"
            >
              <Users className="h-4 w-4" />
              Directory
            </Link>
          </nav>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setPaletteOpen(true)}
            className="hidden items-center gap-2 rounded-md border border-input bg-background px-2.5 py-1.5 text-xs text-muted-foreground hover:bg-accent hover:text-accent-foreground sm:inline-flex cursor-pointer"
          >
            <Search className="h-3.5 w-3.5" />
            <span>Search people...</span>
            <kbd className="rounded border border-border bg-card px-1 text-[10px] font-medium">
              ⌘K
            </kbd>
          </button>

          <Button
            type="button"
            size="sm"
            variant="ghost"
            title="Share & Collaborate"
            onClick={() => setShareModalOpen(true)}
            className="hidden sm:inline-flex"
          >
            <Share2 className="h-4 w-4" />
          </Button>

          <Button
            type="button"
            size="sm"
            variant="ghost"
            title="Backup & Import (JSON / GEDCOM)"
            onClick={() => setDataModalOpen(true)}
            className="hidden sm:inline-flex"
          >
            <Database className="h-4 w-4" />
          </Button>

          <Button
            type="button"
            size="sm"
            variant="ghost"
            title="Add person"
            onClick={() => setCreateOpen(true)}
            className="hidden md:inline-flex"
          >
            <Plus className="h-4 w-4" />
          </Button>

          <span className="hidden text-sm text-muted-foreground lg:inline">
            {user.display_name}
          </span>

          <Button
            variant="outline"
            size="sm"
            disabled={logout.isPending}
            onClick={() =>
              logout.mutate(undefined, {
                onSuccess: () => {
                  void navigate({ to: "/login" });
                },
              })
            }
          >
            <LogOut className="h-3.5 w-3.5" />
            Sign out
          </Button>
        </div>
      </header>

      <main className="flex flex-1 flex-col">{children}</main>

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        onOpenCreatePerson={() => setCreateOpen(true)}
        onOpenDataModal={() => setDataModalOpen(true)}
        onOpenShareModal={() => setShareModalOpen(true)}
      />

      <DataPortabilityModal
        open={dataModalOpen}
        onClose={() => setDataModalOpen(false)}
      />

      <ShareModal
        open={shareModalOpen}
        onClose={() => setShareModalOpen(false)}
      />

      <CreatePersonModal
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onCreated={(person) => {
          void navigate({
            to: "/tree",
            search: { rootPersonId: person.id, selectedPersonId: person.id },
          });
        }}
      />
    </div>
  );
}
