import { useNavigate, useSearch } from "@tanstack/react-router";
import { GitFork, Plus, Search, User } from "lucide-react";
import { useState } from "react";
import { usePeopleList } from "@/api/people";
import { useCircles } from "@/api/social";
import { PersonAvatar } from "@/components/PersonAvatar";
import { PersonInspectorDrawer } from "@/components/PersonInspectorDrawer";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { formatLifespan, getFullName } from "@/lib/person";
import { CreatePersonModal } from "./CreatePersonModal";

type LivingFilter = "all" | "living" | "deceased";

export function DirectoryPage() {
  const navigate = useNavigate({ from: "/people" });
  const search = useSearch({ from: "/people" });

  const [query, setQuery] = useState("");
  const [livingFilter, setLivingFilter] = useState<LivingFilter>("all");
  const [circleFilter, setCircleFilter] = useState("");
  const [createOpen, setCreateOpen] = useState(false);

  const isLivingParam =
    livingFilter === "all" ? undefined : livingFilter === "living";

  const { data: circles = [] } = useCircles();
  const { data, isLoading, error } = usePeopleList({
    q: query,
    circleId: circleFilter || undefined,
    isLiving: isLivingParam,
    limit: 100,
  });

  const people = data?.items ?? [];

  function selectPerson(personId: string) {
    void navigate({
      search: (prev) => ({ ...prev, selectedPersonId: personId }),
    });
  }

  function closeInspector() {
    void navigate({
      search: (prev) => ({ ...prev, selectedPersonId: undefined }),
    });
  }

  function openInTree(personId: string) {
    void navigate({
      to: "/tree",
      search: { rootPersonId: personId, selectedPersonId: personId },
    });
  }

  return (
    <div className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-5 p-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-foreground">
            People Directory
          </h1>
          <p className="text-sm text-muted-foreground">
            {data ? `${data.total} people in your personal graph` : "Loading..."}
          </p>
        </div>
        <Button type="button" onClick={() => setCreateOpen(true)}>
          <Plus className="h-4 w-4" />
          Add person
        </Button>
      </div>

      {/* Search & Filters */}
      <div className="flex flex-wrap items-center gap-3">
        <div className="relative min-w-[240px] flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search by name, nickname, location, or occupation..."
            className="pl-9"
          />
        </div>

        {circles.length > 0 && (
          <select
            aria-label="Filter by circle"
            value={circleFilter}
            onChange={(e) => setCircleFilter(e.target.value)}
            className="h-10 rounded-lg border border-border bg-card px-3 text-xs font-medium text-foreground"
          >
            <option value="">All circles</option>
            {circles.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name} ({c.member_count})
              </option>
            ))}
          </select>
        )}

        <div className="flex rounded-lg border border-border bg-card p-1 text-xs font-medium">
          {(["all", "living", "deceased"] as LivingFilter[]).map((opt) => (
            <button
              key={opt}
              type="button"
              onClick={() => setLivingFilter(opt)}
              className={`rounded-md px-3 py-1.5 capitalize transition-colors cursor-pointer ${
                livingFilter === opt
                  ? "bg-accent text-accent-foreground"
                  : "text-muted-foreground hover:text-foreground"
              }`}
            >
              {opt}
            </button>
          ))}
        </div>
      </div>

      {/* Table */}
      <div className="overflow-hidden rounded-xl border border-border bg-card shadow-xs">
        {isLoading ? (
          <div className="p-10 text-center text-sm text-muted-foreground">
            Loading directory...
          </div>
        ) : error ? (
          <div className="p-10 text-center text-sm text-destructive">
            {error.message}
          </div>
        ) : people.length === 0 ? (
          <div className="flex flex-col items-center justify-center gap-2 p-12 text-center">
            <User className="h-8 w-8 text-muted-foreground/60" />
            <p className="text-sm font-medium text-foreground">
              No people found
            </p>
            <p className="text-xs text-muted-foreground">
              Try a different search term or add someone new to your graph.
            </p>
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-sm">
              <thead className="border-b border-border bg-muted/40 text-xs uppercase tracking-wide text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-medium">Name</th>
                  <th className="px-4 py-3 font-medium">Lifespan</th>
                  <th className="px-4 py-3 font-medium">Location</th>
                  <th className="px-4 py-3 font-medium">Occupation</th>
                  <th className="px-4 py-3 text-right font-medium">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border">
                {people.map((person) => {
                  const selected = search.selectedPersonId === person.id;
                  return (
                    <tr
                      key={person.id}
                      onClick={() => selectPerson(person.id)}
                      className={`cursor-pointer transition-colors hover:bg-muted/40 ${
                        selected ? "bg-accent/50" : ""
                      }`}
                    >
                      <td className="px-4 py-3">
                        <div className="flex items-center gap-3">
                          <PersonAvatar
                            key={person.avatar_url ?? person.id}
                            person={person}
                            size="sm"
                            className="h-8 w-8 ring-0"
                          />
                          <div>
                            <div className="flex items-center gap-1.5 font-medium text-foreground">
                              <span>{getFullName(person)}</span>
                              {person.is_self && (
                                <span className="rounded-full bg-primary/15 px-1.5 py-0.5 text-[10px] font-semibold text-primary">
                                  You
                                </span>
                              )}
                              {!person.is_living && (
                                <span className="rounded-full bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground">
                                  Deceased
                                </span>
                              )}
                            </div>
                            {person.nickname && (
                              <span className="text-xs text-muted-foreground">
                                &ldquo;{person.nickname}&rdquo;
                              </span>
                            )}
                          </div>
                        </div>
                      </td>
                      <td className="px-4 py-3 text-muted-foreground">
                        {formatLifespan(person) ?? "—"}
                      </td>
                      <td className="px-4 py-3 text-muted-foreground">
                        {person.location ?? "—"}
                      </td>
                      <td className="px-4 py-3 text-muted-foreground">
                        {person.occupation ?? "—"}
                      </td>
                      <td className="px-4 py-3 text-right">
                        <Button
                          type="button"
                          size="sm"
                          variant="ghost"
                          onClick={(e) => {
                            e.stopPropagation();
                            openInTree(person.id);
                          }}
                        >
                          <GitFork className="h-3.5 w-3.5" />
                          Tree
                        </Button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <PersonInspectorDrawer
        personId={search.selectedPersonId}
        onClose={closeInspector}
        onSelectPerson={selectPerson}
        onFocusTree={openInTree}
      />

      <CreatePersonModal
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onCreated={(person) => selectPerson(person.id)}
      />
    </div>
  );
}
