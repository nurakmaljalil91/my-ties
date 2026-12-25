import type { Edge, Node } from "@xyflow/react";
import ELK from "elkjs/lib/elk.bundled.js";
import type {
  ChildRelationshipKind,
  FamilyGraphResponse,
  Person,
  UnionRecord,
} from "@/api/client";

export const PERSON_NODE_WIDTH = 228;
export const PERSON_NODE_HEIGHT = 92;
export const UNION_NODE_SIZE = 34;

export interface PersonNodeData extends Record<string, unknown> {
  person: Person;
  isRoot: boolean;
  isSelected: boolean;
}

export interface UnionNodeData extends Record<string, unknown> {
  union: UnionRecord;
}

export type FamilyTreeNode =
  | Node<PersonNodeData, "person">
  | Node<UnionNodeData, "union">;

export interface FamilyTreeLayoutResult {
  nodes: FamilyTreeNode[];
  edges: Edge[];
}

const elk = new ELK();

export function personNodeId(personId: string): string {
  return `person:${personId}`;
}

export function unionNodeId(unionId: string): string {
  return `union:${unionId}`;
}

function isNonBiological(kind: ChildRelationshipKind): boolean {
  return kind !== "biological";
}

function isEndedUnion(union: UnionRecord): boolean {
  return union.union_type === "divorced" || union.union_type === "separated";
}

/**
 * Pure ELKjs layered top-to-bottom layout transformation for the Family Tree.
 * Models people as card nodes and family unions as compact junction nodes so
 * couples, remarriages, single parents, and half-siblings stay readable.
 */
export async function computeFamilyTreeLayout(
  graph: FamilyGraphResponse,
  selectedPersonId?: string,
): Promise<FamilyTreeLayoutResult> {
  if (graph.people.length === 0) {
    return { nodes: [], edges: [] };
  }

  const childrenByUnion = new Map<string, typeof graph.union_children>();
  for (const uc of graph.union_children) {
    const list = childrenByUnion.get(uc.union_id) ?? [];
    list.push(uc);
    childrenByUnion.set(uc.union_id, list);
  }

  const personSet = new Set(graph.people.map((p) => p.id));

  // Only render union junction nodes that actually connect 2 partners or >=1 child
  const visibleUnions = graph.unions.filter((u) => {
    const hasPartnerA = personSet.has(u.partner_a_id);
    const hasPartnerB = Boolean(u.partner_b_id && personSet.has(u.partner_b_id));
    const hasChildren = (childrenByUnion.get(u.id)?.length ?? 0) > 0;
    return hasPartnerA && (hasPartnerB || hasChildren);
  });

  const elkChildren = [
    ...graph.people.map((p) => ({
      id: personNodeId(p.id),
      width: PERSON_NODE_WIDTH,
      height: PERSON_NODE_HEIGHT,
    })),
    ...visibleUnions.map((u) => ({
      id: unionNodeId(u.id),
      width: UNION_NODE_SIZE,
      height: UNION_NODE_SIZE,
    })),
  ];

  const elkEdges: Array<{ id: string; sources: string[]; targets: string[] }> =
    [];
  const rfEdges: Edge[] = [];

  for (const union of visibleUnions) {
    const uNodeId = unionNodeId(union.id);
    const ended = isEndedUnion(union);

    const partnerIds = [union.partner_a_id];
    if (union.partner_b_id && personSet.has(union.partner_b_id)) {
      partnerIds.push(union.partner_b_id);
    }

    for (const partnerId of partnerIds) {
      const edgeId = `partner:${partnerId}->${union.id}`;
      elkEdges.push({
        id: edgeId,
        sources: [personNodeId(partnerId)],
        targets: [uNodeId],
      });
      rfEdges.push({
        id: edgeId,
        source: personNodeId(partnerId),
        target: uNodeId,
        type: "smoothstep",
        style: ended
          ? {
              stroke: "#9ca3af",
              strokeWidth: 1.75,
              strokeDasharray: "5 4",
            }
          : {
              stroke: "#0f766e",
              strokeWidth: 2,
            },
      });
    }

    const unionChildren = childrenByUnion.get(union.id) ?? [];
    for (const uc of unionChildren) {
      if (!personSet.has(uc.child_id)) continue;
      const edgeId = `child:${union.id}->${uc.child_id}`;
      const dashed = isNonBiological(uc.relationship_kind);

      elkEdges.push({
        id: edgeId,
        sources: [uNodeId],
        targets: [personNodeId(uc.child_id)],
      });
      rfEdges.push({
        id: edgeId,
        source: uNodeId,
        target: personNodeId(uc.child_id),
        type: "smoothstep",
        label: dashed ? uc.relationship_kind : undefined,
        labelStyle: dashed ? { fontSize: 10, fill: "#6b7280" } : undefined,
        style: dashed
          ? {
              stroke: "#6b7280",
              strokeWidth: 1.75,
              strokeDasharray: "6 4",
            }
          : {
              stroke: "#475569",
              strokeWidth: 2,
            },
      });
    }
  }

  const laidOut = await elk.layout({
    id: "family-tree-root",
    layoutOptions: {
      "elk.algorithm": "layered",
      "elk.direction": "DOWN",
      "elk.spacing.nodeNode": "44",
      "elk.layered.spacing.nodeNodeBetweenLayers": "68",
      "elk.layered.crossingMinimization.strategy": "LAYER_SWEEP",
      "elk.layered.nodePlacement.strategy": "NETWORK_SIMPLEX",
      "elk.edgeRouting": "ORTHOGONAL",
    },
    children: elkChildren,
    edges: elkEdges,
  });

  const posMap = new Map<string, { x: number; y: number }>();
  for (const child of laidOut.children ?? []) {
    posMap.set(child.id, { x: child.x ?? 0, y: child.y ?? 0 });
  }

  const personNodes: FamilyTreeNode[] = graph.people.map((person) => {
    const id = personNodeId(person.id);
    const pos = posMap.get(id) ?? { x: 0, y: 0 };
    return {
      id,
      type: "person",
      position: pos,
      data: {
        person,
        isRoot: graph.root_person_id === person.id,
        isSelected: selectedPersonId === person.id,
      },
    };
  });

  const unionNodes: FamilyTreeNode[] = visibleUnions.map((union) => {
    const id = unionNodeId(union.id);
    const pos = posMap.get(id) ?? { x: 0, y: 0 };
    return {
      id,
      type: "union",
      position: pos,
      draggable: false,
      selectable: false,
      data: {
        union,
      },
    };
  });

  return {
    nodes: [...personNodes, ...unionNodes],
    edges: rfEdges,
  };
}
