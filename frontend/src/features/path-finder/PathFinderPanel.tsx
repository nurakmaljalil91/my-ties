import { ArrowRight, Route, X } from "lucide-react";
import type { PathScope, Person, ShortestPathResponse } from "@/api/client";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { getFullName } from "@/lib/person";
import { formatPathEdgeLabel } from "@/lib/relationship";

interface PathFinderPanelProps {
  open: boolean;
  people: Person[];
  fromId: string;
  toId: string;
  scope: PathScope;
  result: ShortestPathResponse | undefined;
  isLoading: boolean;
  onChangeFrom: (id: string) => void;
  onChangeTo: (id: string) => void;
  onChangeScope: (scope: PathScope) => void;
  onSelectPerson: (id: string) => void;
  onClear: () => void;
  onClose: () => void;
}

export function PathFinderPanel({
  open,
  people,
  fromId,
  toId,
  scope,
  result,
  isLoading,
  onChangeFrom,
  onChangeTo,
  onChangeScope,
  onSelectPerson,
  onClear,
  onClose,
}: PathFinderPanelProps) {
  if (!open) return null;

  return (
    <div className="pointer-events-auto w-full max-w-md rounded-xl border border-border bg-card/95 p-4 shadow-xl backdrop-blur">
      <div className="mb-3 flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Route className="h-4 w-4 text-amber-600" />
          <h3 className="text-sm font-semibold text-foreground">
            How are we connected?
          </h3>
        </div>
        <button
          type="button"
          onClick={onClose}
          className="rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
          aria-label="Close path finder"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>

      <div className="grid grid-cols-2 gap-2">
        <div className="space-y-1">
          <Label htmlFor="pf-from" className="text-xs">
            From
          </Label>
          <select
            id="pf-from"
            value={fromId}
            onChange={(e) => onChangeFrom(e.target.value)}
            className="flex h-9 w-full rounded-md border border-input bg-card px-2 text-xs"
          >
            <option value="">Select person...</option>
            {people.map((p) => (
              <option key={p.id} value={p.id}>
                {getFullName(p)} {p.is_self ? "(You)" : ""}
              </option>
            ))}
          </select>
        </div>

        <div className="space-y-1">
          <Label htmlFor="pf-to" className="text-xs">
            To
          </Label>
          <select
            id="pf-to"
            value={toId}
            onChange={(e) => onChangeTo(e.target.value)}
            className="flex h-9 w-full rounded-md border border-input bg-card px-2 text-xs"
          >
            <option value="">Select person...</option>
            {people.map((p) => (
              <option key={p.id} value={p.id}>
                {getFullName(p)} {p.is_self ? "(You)" : ""}
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="mt-2.5 flex items-center justify-between gap-2">
        <div className="flex rounded-md border border-border bg-muted/50 p-0.5 text-[11px] font-medium">
          {(["all", "family", "social"] as PathScope[]).map((s) => (
            <button
              key={s}
              type="button"
              onClick={() => onChangeScope(s)}
              className={`rounded px-2 py-1 capitalize transition-colors cursor-pointer ${
                scope === s
                  ? "bg-card text-foreground shadow-xs"
                  : "text-muted-foreground hover:text-foreground"
              }`}
            >
              {s}
            </button>
          ))}
        </div>

        {(fromId || toId) && (
          <Button type="button" size="sm" variant="ghost" onClick={onClear}>
            Clear
          </Button>
        )}
      </div>

      {/* Path Result */}
      {fromId && toId && (
        <div className="mt-3 border-t border-border pt-3">
          {isLoading ? (
            <p className="text-xs text-muted-foreground">Finding shortest path...</p>
          ) : result?.found ? (
            <div className="space-y-2">
              <p className="text-xs font-medium text-foreground">
                {result.degrees === 0
                  ? "Same person"
                  : `${result.degrees} ${result.degrees === 1 ? "degree" : "degrees"} of separation`}
              </p>
              <div className="flex flex-wrap items-center gap-1.5">
                {result.steps.map((step, idx) => (
                  <div
                    key={`${step.person.id}-${idx}`}
                    className="flex items-center gap-1.5"
                  >
                    {step.edge && (
                      <span className="inline-flex items-center gap-1 rounded-full bg-amber-500/15 px-2 py-0.5 text-[10px] font-medium text-amber-800">
                        <ArrowRight className="h-2.5 w-2.5" />
                        {formatPathEdgeLabel(step.edge, step.person.gender)}
                      </span>
                    )}
                    <button
                      type="button"
                      onClick={() => onSelectPerson(step.person.id)}
                      className="rounded-md border border-border bg-background px-2 py-0.5 text-xs font-medium text-foreground hover:border-primary hover:text-primary cursor-pointer"
                    >
                      {getFullName(step.person)}
                    </button>
                  </div>
                ))}
              </div>
            </div>
          ) : (
            <p className="text-xs text-muted-foreground">
              No connection found within {scope} ties.
            </p>
          )}
        </div>
      )}
    </div>
  );
}
