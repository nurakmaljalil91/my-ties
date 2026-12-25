import { Handle, Position, type NodeProps } from "@xyflow/react";
import { Plus } from "lucide-react";
import type { QuickFamilyRelation } from "@/api/client";
import { PersonAvatar } from "@/components/PersonAvatar";
import { formatLifespan, getFullName } from "@/lib/person";
import type { PersonNodeData } from "./layout";
import { useFamilyTreeActions } from "./treeContext";

export function PersonNode({ data }: NodeProps) {
  const { person, isRoot, isSelected } = data as PersonNodeData;
  const { onSelectPerson, onQuickAdd } = useFamilyTreeActions();
  const lifespan = formatLifespan(person);

  function triggerQuickAdd(
    e: React.MouseEvent,
    relation: QuickFamilyRelation,
  ) {
    e.stopPropagation();
    onQuickAdd(person, relation);
  }

  return (
    <div
      onClick={() => onSelectPerson(person.id)}
      className={`group relative flex h-[92px] w-[228px] cursor-pointer items-center gap-3 rounded-xl border bg-card px-3.5 py-2.5 shadow-sm transition-all hover:shadow-md ${
        isSelected
          ? "border-primary ring-2 ring-primary/35"
          : person.is_self
            ? "border-primary/70 ring-1 ring-primary/20"
            : !person.is_living
              ? "border-border/80 bg-muted/60"
              : "border-border hover:border-primary/40"
      }`}
    >
      <Handle
        type="target"
        position={Position.Top}
        className="!h-2 !w-2 !border-0 !bg-muted-foreground/40"
      />

      <PersonAvatar
        key={person.avatar_url ?? person.id}
        person={person}
        size="md"
        className="h-11 w-11 ring-0"
      />

      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-1.5">
          <p className="truncate text-sm font-semibold text-foreground">
            {getFullName(person)}
          </p>
          {person.is_self && (
            <span className="shrink-0 rounded-full bg-primary/15 px-1.5 py-0.5 text-[10px] font-semibold text-primary">
              You
            </span>
          )}
        </div>
        {lifespan && (
          <p className="truncate text-xs text-muted-foreground">{lifespan}</p>
        )}
        {!lifespan && person.location && (
          <p className="truncate text-xs text-muted-foreground">
            {person.location}
          </p>
        )}
        {isRoot && !person.is_self && (
          <span className="mt-0.5 inline-block text-[10px] font-medium text-primary">
            Tree focus
          </span>
        )}
      </div>

      {/* Hover quick-add family action handles */}
      <button
        type="button"
        title="Add parent"
        onClick={(e) => triggerQuickAdd(e, "parent")}
        className="nodrag nopan absolute -top-3 left-1/2 flex h-5 -translate-x-1/2 items-center gap-0.5 rounded-full border border-border bg-card px-1.5 text-[10px] font-medium text-foreground opacity-0 shadow-xs transition-opacity hover:border-primary hover:text-primary group-hover:opacity-100 cursor-pointer"
      >
        <Plus className="h-2.5 w-2.5" />
        Parent
      </button>

      <button
        type="button"
        title="Add partner"
        onClick={(e) => triggerQuickAdd(e, "partner")}
        className="nodrag nopan absolute top-1/2 -right-3 flex h-5 -translate-y-1/2 items-center gap-0.5 rounded-full border border-border bg-card px-1.5 text-[10px] font-medium text-foreground opacity-0 shadow-xs transition-opacity hover:border-primary hover:text-primary group-hover:opacity-100 cursor-pointer"
      >
        <Plus className="h-2.5 w-2.5" />
        Partner
      </button>

      <button
        type="button"
        title="Add child"
        onClick={(e) => triggerQuickAdd(e, "child")}
        className="nodrag nopan absolute -bottom-3 left-1/2 flex h-5 -translate-x-1/2 items-center gap-0.5 rounded-full border border-border bg-card px-1.5 text-[10px] font-medium text-foreground opacity-0 shadow-xs transition-opacity hover:border-primary hover:text-primary group-hover:opacity-100 cursor-pointer"
      >
        <Plus className="h-2.5 w-2.5" />
        Child
      </button>

      <Handle
        type="source"
        position={Position.Bottom}
        className="!h-2 !w-2 !border-0 !bg-muted-foreground/40"
      />
    </div>
  );
}
