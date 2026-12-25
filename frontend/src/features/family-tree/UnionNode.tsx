import { Handle, Position, type NodeProps } from "@xyflow/react";
import { Heart, HeartCrack, Users } from "lucide-react";
import { formatUnionType } from "@/lib/person";
import type { UnionNodeData } from "./layout";

export function UnionNode({ data }: NodeProps) {
  const { union } = data as UnionNodeData;
  const ended =
    union.union_type === "divorced" || union.union_type === "separated";
  const single = union.partner_b_id === null;

  return (
    <div
      title={formatUnionType(union.union_type)}
      className={`flex h-[34px] w-[34px] items-center justify-center rounded-full border shadow-xs ${
        ended
          ? "border-muted-foreground/40 bg-muted text-muted-foreground"
          : single
            ? "border-border bg-card text-muted-foreground"
            : "border-primary/40 bg-accent text-primary"
      }`}
    >
      <Handle
        type="target"
        position={Position.Top}
        className="!h-1.5 !w-1.5 !border-0 !bg-transparent"
      />
      {ended ? (
        <HeartCrack className="h-3.5 w-3.5" />
      ) : single ? (
        <Users className="h-3.5 w-3.5" />
      ) : (
        <Heart className="h-3.5 w-3.5 fill-current/15" />
      )}
      <Handle
        type="source"
        position={Position.Bottom}
        className="!h-1.5 !w-1.5 !border-0 !bg-transparent"
      />
    </div>
  );
}
