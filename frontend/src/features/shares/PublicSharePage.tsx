import { useParams } from "@tanstack/react-router";
import {
  Background,
  Controls,
  Handle,
  Position,
  ReactFlow,
  type Edge,
  type NodeProps,
  type NodeTypes,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import {
  CheckCircle2,
  Heart,
  MessageSquarePlus,
  Network,
  ShieldCheck,
  X,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import ForceGraph2D, {
  type LinkObject,
  type NodeObject,
} from "react-force-graph-2d";
import type {
  FamilyGraphResponse,
  Person,
  PublicPerson,
  PublicShareResponse,
} from "@/api/client";
import { usePublicShare, useSubmitContribution } from "@/api/shares";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  computeFamilyTreeLayout,
  type FamilyTreeNode,
  type PersonNodeData,
} from "@/features/family-tree/layout";
import { UnionNode } from "@/features/family-tree/UnionNode";
import { formatLifespan, getFullName, getInitials } from "@/lib/person";

function ReadOnlyPersonNode({ data }: NodeProps) {
  const { person } = data as PersonNodeData;
  const lifespan = formatLifespan(person);
  return (
    <div
      className={`flex h-[92px] w-[228px] items-center gap-3 rounded-xl border bg-card px-3.5 py-2.5 shadow-sm ${
        !person.is_living ? "border-border/80 bg-muted/60" : "border-border"
      }`}
    >
      <Handle
        type="target"
        position={Position.Top}
        className="!h-2 !w-2 !border-0 !bg-muted-foreground/40"
      />
      <div
        className={`flex h-11 w-11 shrink-0 items-center justify-center rounded-full text-xs font-semibold ${
          !person.is_living
            ? "bg-muted-foreground/15 text-muted-foreground"
            : "bg-accent text-accent-foreground"
        }`}
      >
        {getInitials(person)}
      </div>
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-semibold text-foreground">
          {getFullName(person)}
        </p>
        {lifespan && (
          <p className="truncate text-xs text-muted-foreground">{lifespan}</p>
        )}
        {!lifespan && person.location && (
          <p className="truncate text-xs text-muted-foreground">
            {person.location}
          </p>
        )}
      </div>
      <Handle
        type="source"
        position={Position.Bottom}
        className="!h-2 !w-2 !border-0 !bg-muted-foreground/40"
      />
    </div>
  );
}

const readOnlyNodeTypes: NodeTypes = {
  person: ReadOnlyPersonNode,
  union: UnionNode,
};

function toLayoutGraph(share: PublicShareResponse): FamilyGraphResponse {
  const now = "2026-01-01T00:00:00Z";
  const people: Person[] = share.people.map((p: PublicPerson) => ({
    ...p,
    owner_id: "public",
    is_self: false,
    avatar_url: null,
    bio: null,
    contact_info: {},
    created_at: now,
    updated_at: now,
  }));

  return {
    root_person_id: share.root_person_id ?? null,
    people,
    unions: share.unions.map((u) => ({
      ...u,
      owner_id: "public",
      start_date: null,
      end_date: null,
      notes: null,
      created_at: now,
      updated_at: now,
    })),
    union_children: share.union_children.map((uc) => ({
      ...uc,
      created_at: now,
    })),
  };
}

interface PublicForceNode extends NodeObject {
  id: string;
  person: PublicPerson;
}

interface PublicForceLink extends LinkObject<PublicForceNode> {
  id: string;
  category: string;
  label: string;
}

export function PublicSharePage() {
  const { token } = useParams({ from: "/share/$token" });
  const { data: share, isLoading, error } = usePublicShare(token);
  const submitContrib = useSubmitContribution(token);

  const [nodes, setNodes] = useState<FamilyTreeNode[]>([]);
  const [edges, setEdges] = useState<Edge[]>([]);
  const [suggestOpen, setSuggestOpen] = useState(false);
  const [submittedOk, setSubmittedOk] = useState(false);

  // Suggestion form state
  const [contributorName, setContributorName] = useState("");
  const [targetPersonId, setTargetPersonId] = useState("");
  const [relation, setRelation] = useState("");
  const [proposedFirst, setProposedFirst] = useState("");
  const [proposedLast, setProposedLast] = useState("");
  const [proposedBirth, setProposedBirth] = useState("");
  const [proposedDeath, setProposedDeath] = useState("");
  const [note, setNote] = useState("");

  const circleCanvasRef = useRef<HTMLDivElement | null>(null);
  const [dims, setDims] = useState({ width: 900, height: 620 });

  useEffect(() => {
    if (!share || share.scope !== "family_branch") return;
    let cancelled = false;
    void computeFamilyTreeLayout(toLayoutGraph(share)).then((res) => {
      if (!cancelled) {
        setNodes(res.nodes);
        setEdges(res.edges);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [share]);

  useEffect(() => {
    const el = circleCanvasRef.current;
    if (!el) return;
    const update = () =>
      setDims({
        width: Math.max(320, el.clientWidth),
        height: Math.max(320, el.clientHeight),
      });
    update();
    const ro = new ResizeObserver(update);
    ro.observe(el);
    return () => ro.disconnect();
  }, [share?.scope]);

  const forceData = useMemo(() => {
    if (!share || share.scope !== "circle") return { nodes: [], links: [] };
    const fNodes: PublicForceNode[] = share.people.map((p) => ({
      id: p.id,
      person: p,
    }));
    const fLinks: PublicForceLink[] = share.edges.map((e) => ({
      id: e.id,
      source: e.source,
      target: e.target,
      category: e.category,
      label: e.label,
    }));
    return { nodes: fNodes, links: fLinks };
  }, [share]);

  function handleSubmitSuggestion(e: FormEvent) {
    e.preventDefault();
    submitContrib.mutate(
      {
        contributor_name: contributorName,
        target_person_id: targetPersonId || null,
        relation: relation || null,
        proposed_first_name: proposedFirst || null,
        proposed_last_name: proposedLast || null,
        proposed_birth_date: proposedBirth || null,
        proposed_death_date: proposedDeath || null,
        note,
      },
      {
        onSuccess: () => {
          setSubmittedOk(true);
          setProposedFirst("");
          setProposedLast("");
          setProposedBirth("");
          setProposedDeath("");
          setNote("");
        },
      },
    );
  }

  if (isLoading) {
    return (
      <div className="flex min-h-screen items-center justify-center text-sm text-muted-foreground">
        Loading shared view...
      </div>
    );
  }

  if (error || !share) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center gap-2 p-6 text-center">
        <Heart className="h-8 w-8 text-muted-foreground/50" />
        <h1 className="text-lg font-semibold text-foreground">
          Share link unavailable
        </h1>
        <p className="text-sm text-muted-foreground">
          {error?.message ?? "This link may have expired or been revoked."}
        </p>
      </div>
    );
  }

  const circleColor = share.circle_color ?? "#6366f1";

  return (
    <div className="flex min-h-screen flex-col bg-background">
      <header className="flex h-14 flex-wrap items-center justify-between gap-3 border-b border-border bg-card px-4">
        <div className="flex items-center gap-3 min-w-0">
          <span className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary text-primary-foreground">
            <Network className="h-4 w-4" />
          </span>
          <div className="min-w-0">
            <h1 className="truncate text-sm font-semibold text-foreground">
              {share.title}
            </h1>
            <p className="flex items-center gap-1.5 text-[11px] text-muted-foreground">
              <ShieldCheck className="h-3 w-3 text-primary" />
              Read-only shared view · Private notes &amp; contacts hidden
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <span className="hidden rounded-full bg-muted px-2.5 py-1 text-xs font-medium text-muted-foreground sm:inline">
            {share.people.length}{" "}
            {share.people.length === 1 ? "person" : "people"}
          </span>
          {share.allow_contributions && (
            <Button
              type="button"
              size="sm"
              onClick={() => {
                setSubmittedOk(false);
                setSuggestOpen(true);
              }}
            >
              <MessageSquarePlus className="h-3.5 w-3.5" />
              Suggest addition
            </Button>
          )}
        </div>
      </header>

      <main className="relative flex-1">
        {share.scope === "family_branch" ? (
          <div className="h-[calc(100vh-3.5rem)] w-full">
            <ReactFlow
              nodes={nodes}
              edges={edges}
              nodeTypes={readOnlyNodeTypes}
              fitView
              nodesDraggable={false}
              nodesConnectable={false}
              proOptions={{ hideAttribution: true }}
            >
              <Background gap={20} size={1} color="#d6d3d1" />
              <Controls showInteractive={false} />
            </ReactFlow>
          </div>
        ) : (
          <div
            ref={circleCanvasRef}
            className="h-[calc(100vh-3.5rem)] w-full bg-background"
          >
            <ForceGraph2D
              width={dims.width}
              height={dims.height}
              graphData={forceData}
              backgroundColor="#faf9f6"
              nodeCanvasObject={(node, ctx, globalScale) => {
                const fn = node as PublicForceNode;
                const x = fn.x ?? 0;
                const y = fn.y ?? 0;
                const r = 9;
                ctx.beginPath();
                ctx.arc(x, y, r, 0, 2 * Math.PI);
                ctx.fillStyle = circleColor;
                ctx.fill();
                ctx.lineWidth = 1.5 / Math.sqrt(globalScale);
                ctx.strokeStyle = "#ffffff";
                ctx.stroke();

                ctx.font = `600 ${Math.max(4.5, r * 0.7)}px system-ui, sans-serif`;
                ctx.textAlign = "center";
                ctx.textBaseline = "middle";
                ctx.fillStyle = "#ffffff";
                ctx.fillText(getInitials(fn.person), x, y + 0.4);

                ctx.font = `500 ${Math.max(9.5, 11 / Math.sqrt(globalScale))}px system-ui, sans-serif`;
                ctx.textBaseline = "top";
                ctx.fillStyle = "#1c1917";
                ctx.fillText(getFullName(fn.person), x, y + r + 3.5);
              }}
              linkColor={(link) =>
                (link as PublicForceLink).category === "romantic"
                  ? "#e11d48"
                  : "#6366f1"
              }
              linkWidth={2}
              linkLabel={(link) => (link as PublicForceLink).label}
            />
          </div>
        )}
      </main>

      {/* Family Contribution Modal */}
      {suggestOpen && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
          role="dialog"
          aria-modal="true"
          aria-label="Suggest addition or correction"
        >
          <div className="max-h-[90vh] w-full max-w-md overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
            <div className="flex items-center justify-between border-b border-border px-5 py-4">
              <h2 className="text-base font-semibold text-foreground">
                Suggest an addition or correction
              </h2>
              <button
                type="button"
                onClick={() => setSuggestOpen(false)}
                className="rounded p-1 text-muted-foreground hover:bg-muted cursor-pointer"
                aria-label="Close"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {submittedOk ? (
              <div className="space-y-4 p-6 text-center">
                <CheckCircle2 className="mx-auto h-10 w-10 text-primary" />
                <div>
                  <p className="font-semibold text-foreground">
                    Suggestion sent!
                  </p>
                  <p className="mt-1 text-xs text-muted-foreground">
                    The tree owner will review your suggestion and add it to the
                    map.
                  </p>
                </div>
                <Button type="button" onClick={() => setSuggestOpen(false)}>
                  Done
                </Button>
              </div>
            ) : (
              <form
                onSubmit={handleSubmitSuggestion}
                className="space-y-3.5 p-5"
              >
                {submitContrib.error && (
                  <p className="rounded-md bg-destructive/10 px-3 py-2 text-xs text-destructive">
                    {submitContrib.error.message}
                  </p>
                )}

                <div className="space-y-1">
                  <Label htmlFor="c-name">Your name *</Label>
                  <Input
                    id="c-name"
                    required
                    placeholder="e.g., Cousin Nadia"
                    value={contributorName}
                    onChange={(e) => setContributorName(e.target.value)}
                  />
                </div>

                <div className="grid grid-cols-2 gap-2.5">
                  <div className="space-y-1">
                    <Label htmlFor="c-target">Related to (optional)</Label>
                    <select
                      id="c-target"
                      value={targetPersonId}
                      onChange={(e) => setTargetPersonId(e.target.value)}
                      className="flex h-10 w-full rounded-md border border-input bg-card px-2 text-xs"
                    >
                      <option value="">General note</option>
                      {share.people.map((p) => (
                        <option key={p.id} value={p.id}>
                          {getFullName(p)}
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="space-y-1">
                    <Label htmlFor="c-rel">Relationship (optional)</Label>
                    <select
                      id="c-rel"
                      value={relation}
                      onChange={(e) => setRelation(e.target.value)}
                      className="flex h-10 w-full rounded-md border border-input bg-card px-2 text-xs"
                    >
                      <option value="">Correction / note only</option>
                      <option value="parent">Add Parent</option>
                      <option value="partner">Add Partner</option>
                      <option value="child">Add Child</option>
                      <option value="sibling">Add Sibling</option>
                    </select>
                  </div>
                </div>

                {relation && (
                  <>
                    <div className="grid grid-cols-2 gap-2.5">
                      <div className="space-y-1">
                        <Label htmlFor="c-first">Relative first name *</Label>
                        <Input
                          id="c-first"
                          required
                          value={proposedFirst}
                          onChange={(e) => setProposedFirst(e.target.value)}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="c-last">Last name</Label>
                        <Input
                          id="c-last"
                          value={proposedLast}
                          onChange={(e) => setProposedLast(e.target.value)}
                        />
                      </div>
                    </div>

                    <div className="grid grid-cols-2 gap-2.5">
                      <div className="space-y-1">
                        <Label htmlFor="c-bday">Birth date</Label>
                        <Input
                          id="c-bday"
                          type="date"
                          value={proposedBirth}
                          onChange={(e) => setProposedBirth(e.target.value)}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="c-dday">Death date</Label>
                        <Input
                          id="c-dday"
                          type="date"
                          value={proposedDeath}
                          onChange={(e) => setProposedDeath(e.target.value)}
                        />
                      </div>
                    </div>
                  </>
                )}

                <div className="space-y-1">
                  <Label htmlFor="c-note">Details / note *</Label>
                  <textarea
                    id="c-note"
                    required
                    rows={3}
                    placeholder="Share a missing relative, birth year, or correction..."
                    value={note}
                    onChange={(e) => setNote(e.target.value)}
                    className="flex w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
                  />
                </div>

                <div className="flex justify-end gap-2 pt-1">
                  <Button
                    type="button"
                    variant="outline"
                    onClick={() => setSuggestOpen(false)}
                  >
                    Cancel
                  </Button>
                  <Button type="submit" disabled={submitContrib.isPending}>
                    {submitContrib.isPending ? "Sending..." : "Send suggestion"}
                  </Button>
                </div>
              </form>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
