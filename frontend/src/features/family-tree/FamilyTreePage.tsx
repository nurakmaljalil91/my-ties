import {
  Background,
  Controls,
  MiniMap,
  ReactFlow,
  ReactFlowProvider,
  useReactFlow,
  type Edge,
  type NodeTypes,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { useNavigate, useSearch } from "@tanstack/react-router";
import { Crosshair, Maximize2, Plus, RotateCcw } from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useCurrentUser } from "@/api/auth";
import type { Person, QuickFamilyRelation } from "@/api/client";
import { useFamilyGraph } from "@/api/people";
import { PersonInspectorDrawer } from "@/components/PersonInspectorDrawer";
import { Button } from "@/components/ui/button";
import { CreatePersonModal } from "@/features/directory/CreatePersonModal";
import {
  computeFamilyTreeLayout,
  personNodeId,
  type FamilyTreeNode,
} from "./layout";
import { PersonNode } from "./PersonNode";
import { QuickFamilyModal } from "./QuickFamilyModal";
import { FamilyTreeActionsContext } from "./treeContext";
import { UnionNode } from "./UnionNode";

const nodeTypes: NodeTypes = {
  person: PersonNode,
  union: UnionNode,
};

function FamilyTreeCanvasInner() {
  const navigate = useNavigate({ from: "/tree" });
  const search = useSearch({ from: "/tree" });
  const { data: currentUser } = useCurrentUser();
  const { fitView, setCenter } = useReactFlow();

  const [upDepth, setUpDepth] = useState(4);
  const [downDepth, setDownDepth] = useState(4);
  const [nodes, setNodes] = useState<FamilyTreeNode[]>([]);
  const [edges, setEdges] = useState<Edge[]>([]);
  const [quickAddState, setQuickAddState] = useState<{
    person: Person;
    relation: QuickFamilyRelation;
  } | null>(null);
  const [createModalOpen, setCreateModalOpen] = useState(false);

  const {
    data: graph,
    isLoading,
    error,
  } = useFamilyGraph({
    rootPersonId: search.rootPersonId,
    upDepth,
    downDepth,
  });

  useEffect(() => {
    let cancelled = false;
    if (!graph) return;

    void computeFamilyTreeLayout(graph, search.selectedPersonId).then(
      (result) => {
        if (!cancelled) {
          setNodes(result.nodes);
          setEdges(result.edges);
        }
      },
    );

    return () => {
      cancelled = true;
    };
  }, [graph, search.selectedPersonId]);

  // Fit view when root or graph node count changes
  const graphSignature = `${graph?.root_person_id ?? ""}:${graph?.people.length ?? 0}:${graph?.unions.length ?? 0}`;
  useEffect(() => {
    if (nodes.length === 0) return;
    const timer = window.setTimeout(() => {
      void fitView({ padding: 0.25, duration: 250 });
    }, 50);
    return () => window.clearTimeout(timer);
  }, [graphSignature, fitView, nodes.length]);

  const handleSelectPerson = useCallback(
    (personId: string) => {
      void navigate({
        search: (prev) => ({ ...prev, selectedPersonId: personId }),
      });
    },
    [navigate],
  );

  const handleCloseInspector = useCallback(() => {
    void navigate({
      search: (prev) => ({ ...prev, selectedPersonId: undefined }),
    });
  }, [navigate]);

  const handleFocusTree = useCallback(
    (personId: string) => {
      void navigate({
        search: (prev) => ({
          ...prev,
          rootPersonId: personId,
          selectedPersonId: personId,
        }),
      });
    },
    [navigate],
  );

  const handleCenterOnSelf = useCallback(() => {
    const selfId = currentUser?.self_person_id;
    if (!selfId) return;
    const selfNode = nodes.find((n) => n.id === personNodeId(selfId));
    if (selfNode) {
      void setCenter(selfNode.position.x + 114, selfNode.position.y + 46, {
        zoom: 1,
        duration: 300,
      });
      handleSelectPerson(selfId);
    } else {
      void navigate({
        search: { rootPersonId: undefined, selectedPersonId: selfId },
      });
    }
  }, [currentUser?.self_person_id, handleSelectPerson, navigate, nodes, setCenter]);

  const actions = useMemo(
    () => ({
      onSelectPerson: handleSelectPerson,
      onQuickAdd: (person: Person, relation: QuickFamilyRelation) =>
        setQuickAddState({ person, relation }),
    }),
    [handleSelectPerson],
  );

  const anchorUnions = useMemo(() => {
    if (!quickAddState || !graph) return [];
    const pid = quickAddState.person.id;
    return graph.unions.filter(
      (u) => u.partner_a_id === pid || u.partner_b_id === pid,
    );
  }, [graph, quickAddState]);

  return (
    <FamilyTreeActionsContext.Provider value={actions}>
      <div className="relative flex flex-1 flex-col overflow-hidden">
        {/* Top Floating Controls Bar */}
        <div className="pointer-events-none absolute top-3 right-3 left-3 z-10 flex flex-wrap items-center justify-between gap-2">
          <div className="pointer-events-auto flex flex-wrap items-center gap-2 rounded-lg border border-border bg-card/95 px-2.5 py-1.5 shadow-sm backdrop-blur">
            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => void fitView({ padding: 0.25, duration: 250 })}
            >
              <Maximize2 className="h-3.5 w-3.5" />
              Fit view
            </Button>

            {currentUser?.self_person_id && (
              <Button
                type="button"
                size="sm"
                variant="ghost"
                onClick={handleCenterOnSelf}
              >
                <Crosshair className="h-3.5 w-3.5" />
                Center on me
              </Button>
            )}

            {search.rootPersonId && (
              <Button
                type="button"
                size="sm"
                variant="outline"
                onClick={() =>
                  void navigate({
                    search: (prev) => ({ ...prev, rootPersonId: undefined }),
                  })
                }
              >
                <RotateCcw className="h-3.5 w-3.5" />
                Reset root
              </Button>
            )}

            <div className="hidden h-4 w-px bg-border sm:block" />

            <div className="hidden items-center gap-2 text-xs text-muted-foreground sm:flex">
              <label className="flex items-center gap-1">
                Up
                <select
                  value={upDepth}
                  onChange={(e) => setUpDepth(Number(e.target.value))}
                  className="rounded border border-input bg-card px-1.5 py-0.5 text-foreground"
                >
                  {[1, 2, 3, 4, 6, 8].map((n) => (
                    <option key={n} value={n}>
                      {n}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex items-center gap-1">
                Down
                <select
                  value={downDepth}
                  onChange={(e) => setDownDepth(Number(e.target.value))}
                  className="rounded border border-input bg-card px-1.5 py-0.5 text-foreground"
                >
                  {[1, 2, 3, 4, 6, 8].map((n) => (
                    <option key={n} value={n}>
                      {n}
                    </option>
                  ))}
                </select>
              </label>
            </div>
          </div>

          <div className="pointer-events-auto flex items-center gap-2">
            {graph && (
              <span className="hidden rounded-lg border border-border bg-card/95 px-2.5 py-1.5 text-xs text-muted-foreground shadow-sm backdrop-blur md:inline-block">
                {graph.people.length}{" "}
                {graph.people.length === 1 ? "person" : "people"} in view · Hover
                a card to add relatives
              </span>
            )}
            <Button
              type="button"
              size="sm"
              onClick={() => setCreateModalOpen(true)}
            >
              <Plus className="h-3.5 w-3.5" />
              Add person
            </Button>
          </div>
        </div>

        {/* Canvas */}
        <div className="h-[calc(100vh-3.5rem)] w-full">
          {isLoading ? (
            <div className="flex h-full items-center justify-center text-sm text-muted-foreground">
              Loading family tree...
            </div>
          ) : error ? (
            <div className="flex h-full items-center justify-center text-sm text-destructive">
              {error.message}
            </div>
          ) : (
            <ReactFlow
              nodes={nodes}
              edges={edges}
              nodeTypes={nodeTypes}
              fitView
              minZoom={0.2}
              maxZoom={1.75}
              proOptions={{ hideAttribution: true }}
              onPaneClick={handleCloseInspector}
            >
              <Background gap={20} size={1} color="#d6d3d1" />
              <Controls position="bottom-left" />
              <MiniMap
                position="bottom-right"
                pannable
                zoomable
                nodeColor={(node) =>
                  node.type === "union" ? "#0f766e" : "#a8a29e"
                }
              />
            </ReactFlow>
          )}
        </div>

        <PersonInspectorDrawer
          personId={search.selectedPersonId}
          onClose={handleCloseInspector}
          onSelectPerson={handleSelectPerson}
          onFocusTree={handleFocusTree}
        />

        {quickAddState && (
          <QuickFamilyModal
            key={`${quickAddState.person.id}-${quickAddState.relation}`}
            anchor={quickAddState.person}
            initialRelation={quickAddState.relation}
            anchorUnions={anchorUnions}
            onClose={() => setQuickAddState(null)}
            onSuccess={(created) => handleSelectPerson(created.id)}
          />
        )}

        <CreatePersonModal
          open={createModalOpen}
          onClose={() => setCreateModalOpen(false)}
          onCreated={(person) => handleFocusTree(person.id)}
        />
      </div>
    </FamilyTreeActionsContext.Provider>
  );
}

export function FamilyTreePage() {
  return (
    <ReactFlowProvider>
      <FamilyTreeCanvasInner />
    </ReactFlowProvider>
  );
}
