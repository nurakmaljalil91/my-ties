import { Plus, Trash2, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import {
  useCircles,
  useCreateCircle,
  useDeleteCircle,
  useUpdateCircle,
} from "@/api/social";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { CIRCLE_COLOR_PRESETS } from "@/lib/relationship";

interface ManageCirclesModalProps {
  open: boolean;
  onClose: () => void;
}

export function ManageCirclesModal({ open, onClose }: ManageCirclesModalProps) {
  const { data: circles = [] } = useCircles();
  const createCircle = useCreateCircle();
  const updateCircle = useUpdateCircle();
  const deleteCircle = useDeleteCircle();

  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [color, setColor] = useState<string>(CIRCLE_COLOR_PRESETS[0]);

  if (!open) return null;

  function handleCreate(e: FormEvent) {
    e.preventDefault();
    createCircle.mutate(
      {
        name,
        description: description || null,
        color,
      },
      {
        onSuccess: () => {
          setName("");
          setDescription("");
        },
      },
    );
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="circles-modal-title"
    >
      <div className="max-h-[88vh] w-full max-w-lg overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <div>
            <h2
              id="circles-modal-title"
              className="text-base font-semibold text-foreground"
            >
              Manage Circles
            </h2>
            <p className="text-xs text-muted-foreground">
              Group friends, family branches, school, work, or hobby clusters.
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md p-1 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer"
            aria-label="Close"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="space-y-5 p-5">
          {/* Create form */}
          <form
            onSubmit={handleCreate}
            className="space-y-3 rounded-lg border border-border bg-muted/30 p-3.5"
          >
            {createCircle.error && (
              <p className="text-xs text-destructive">
                {createCircle.error.message}
              </p>
            )}
            <div className="grid grid-cols-2 gap-2.5">
              <div className="space-y-1">
                <Label htmlFor="circle-name">Circle name *</Label>
                <Input
                  id="circle-name"
                  required
                  placeholder="e.g., College, Running Club"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                />
              </div>
              <div className="space-y-1">
                <Label htmlFor="circle-desc">Description</Label>
                <Input
                  id="circle-desc"
                  placeholder="Optional note"
                  value={description}
                  onChange={(e) => setDescription(e.target.value)}
                />
              </div>
            </div>

            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-1.5">
                {CIRCLE_COLOR_PRESETS.map((hex) => (
                  <button
                    key={hex}
                    type="button"
                    aria-label={`Color ${hex}`}
                    onClick={() => setColor(hex)}
                    style={{ backgroundColor: hex }}
                    className={`h-6 w-6 rounded-full transition-transform cursor-pointer ${
                      color === hex
                        ? "scale-110 ring-2 ring-foreground ring-offset-2"
                        : "opacity-80 hover:opacity-100"
                    }`}
                  />
                ))}
              </div>
              <Button type="submit" size="sm" disabled={createCircle.isPending}>
                <Plus className="h-3.5 w-3.5" />
                Create
              </Button>
            </div>
          </form>

          {/* Existing circles */}
          <div className="space-y-2">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              Your Circles ({circles.length})
            </h3>
            {circles.length === 0 ? (
              <p className="py-4 text-center text-xs text-muted-foreground">
                No circles yet. Create one above to color-code and filter your
                Social Web.
              </p>
            ) : (
              <div className="divide-y divide-border rounded-lg border border-border">
                {circles.map((circle) => (
                  <div
                    key={circle.id}
                    className="flex items-center justify-between gap-3 px-3.5 py-2.5"
                  >
                    <div className="flex items-center gap-2.5 min-w-0">
                      <input
                        type="color"
                        aria-label={`Change color for ${circle.name}`}
                        value={circle.color}
                        onChange={(e) =>
                          updateCircle.mutate({
                            id: circle.id,
                            payload: { color: e.target.value },
                          })
                        }
                        className="h-6 w-6 shrink-0 cursor-pointer rounded border-0 bg-transparent p-0"
                      />
                      <div className="min-w-0">
                        <p className="truncate text-sm font-medium text-foreground">
                          {circle.name}
                        </p>
                        <p className="truncate text-xs text-muted-foreground">
                          {circle.member_count}{" "}
                          {circle.member_count === 1 ? "member" : "members"}
                          {circle.description ? ` · ${circle.description}` : ""}
                        </p>
                      </div>
                    </div>

                    <button
                      type="button"
                      title="Delete circle"
                      onClick={() => deleteCircle.mutate(circle.id)}
                      className="rounded p-1.5 text-muted-foreground hover:bg-destructive/10 hover:text-destructive cursor-pointer"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
