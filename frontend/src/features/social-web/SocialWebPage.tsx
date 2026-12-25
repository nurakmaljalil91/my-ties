import { useNavigate, useSearch } from "@tanstack/react-router";
import { Heart, Maximize2, Plus, Route, Tags, Users } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import ForceGraph2D, {
  type ForceGraphMethods,
  type LinkObject,
  type NodeObject,
} from "react-force-graph-2d";
import { useCurrentUser } from "@/api/auth";
import type {
  CircleWithCount,
  NetworkEdge,
  NetworkNode,
  PathScope,
} from "@/api/client";
import { usePeopleList } from "@/api/people";
import {
  useGraphStats,
  useNetworkGraph,
  useShortestPath,
} from "@/api/social";
import { PersonInspectorDrawer } from "@/components/PersonInspectorDrawer";
import { Button } from "@/components/ui/button";
import { PathFinderPanel } from "@/features/path-finder/PathFinderPanel";
import { getFullName, getInitials } from "@/lib/person";
import { AddRelationshipModal } from "./AddRelationshipModal";
import { ManageCirclesModal } from "./ManageCirclesModal";

interface ForceNode extends NodeObject {
  id: string;
  nodeData: NetworkNode;
  primaryColor: string;
  ringColors: string[];
}

interface ForceLink extends LinkObject<ForceNode> {
  id: string;
  edgeData: NetworkEdge;
}

export function SocialWebPage() {
  const navigate = useNavigate({ from: "/web" });
  const search = useSearch({ from: "/web" });
  const { data: currentUser } = useCurrentUser();

  const containerRef = useRef<HTMLDivElement | null>(null);
  const fgRef = useRef<ForceGraphMethods<ForceNode, ForceLink> | undefined>(
    undefined,
  );
  const avatarImagesRef = useRef<Map<string, HTMLImageElement>>(new Map());
  const [dimensions, setDimensions] = useState({ width: 900, height: 640 });
  const [addTieOpen, setAddTieOpen] = useState(false);
  const [circlesModalOpen, setCirclesModalOpen] = useState(false);

  // Path finder state
  const [pathOpen, setPathOpen] = useState(Boolean(search.pathOpen));
  const [pathFrom, setPathFrom] = useState("");
  const [pathTo, setPathTo] = useState("");
  const [pathScope, setPathScope] = useState<PathScope>("all");

  useEffect(() => {
    if (search.pathOpen) setPathOpen(true);
  }, [search.pathOpen]);

  useEffect(() => {
    if (!pathFrom && currentUser?.self_person_id) {
      setPathFrom(currentUser.self_person_id);
    }
  }, [currentUser?.self_person_id, pathFrom]);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const update = () => {
      setDimensions({
        width: Math.max(320, el.clientWidth),
        height: Math.max(320, el.clientHeight),
      });
    };
    update();
    const ro = new ResizeObserver(update);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const activeCircleIds = useMemo(
    () =>
      search.circleIds
        ? search.circleIds
            .split(",")
            .map((s) => s.trim())
            .filter(Boolean)
        : [],
    [search.circleIds],
  );
  const includeFamily = search.includeFamily ?? true;

  const { data: graph, isLoading, error } = useNetworkGraph({
    circleIds: activeCircleIds,
    includeFamily,
    minCloseness: search.minCloseness,
  });
  const { data: stats } = useGraphStats();
  const { data: allPeople } = usePeopleList({ limit: 200 }, pathOpen);

  const { data: pathResult, isLoading: pathLoading } = useShortestPath({
    from: pathFrom || undefined,
    to: pathTo || undefined,
    scope: pathScope,
  });

  const circleColorMap = useMemo(() => {
    const map = new Map<string, CircleWithCount>();
    for (const c of graph?.circles ?? []) {
      map.set(c.id, c);
    }
    return map;
  }, [graph?.circles]);

  const { highlightedNodeIds, highlightedPairKeys } = useMemo(() => {
    const nodeIds = new Set<string>();
    const pairKeys = new Set<string>();
    if (pathResult?.found && pathResult.steps.length > 0) {
      for (let i = 0; i < pathResult.steps.length; i++) {
        const curr = pathResult.steps[i].person.id;
        nodeIds.add(curr);
        if (i > 0) {
          const prev = pathResult.steps[i - 1].person.id;
          pairKeys.add(prev < curr ? `${prev}:${curr}` : `${curr}:${prev}`);
        }
      }
    }
    return { highlightedNodeIds: nodeIds, highlightedPairKeys: pairKeys };
  }, [pathResult]);

  const hasActivePath = highlightedNodeIds.size > 0;

  const forceData = useMemo(() => {
    const nodes: ForceNode[] = (graph?.nodes ?? []).map((n) => {
      const colors = n.circle_ids
        .map((cid) => circleColorMap.get(cid)?.color)
        .filter((c): c is string => Boolean(c));
      const primaryColor = n.person.is_self
        ? "#0f766e"
        : (colors[0] ?? "#64748b");
      return {
        id: n.person.id,
        nodeData: n,
        primaryColor,
        ringColors: colors,
      };
    });

    const links: ForceLink[] = (graph?.edges ?? []).map((e) => ({
      id: e.id,
      source: e.source,
      target: e.target,
      edgeData: e,
    }));

    return { nodes, links };
  }, [circleColorMap, graph?.edges, graph?.nodes]);

  const toggleCircleFilter = useCallback(
    (circleId: string) => {
      const next = activeCircleIds.includes(circleId)
        ? activeCircleIds.filter((id) => id !== circleId)
        : [...activeCircleIds, circleId];
      void navigate({
        search: (prev) => ({
          ...prev,
          circleIds: next.length > 0 ? next.join(",") : undefined,
        }),
      });
    },
    [activeCircleIds, navigate],
  );

  const selectPerson = useCallback(
    (personId: string) => {
      void navigate({
        search: (prev) => ({ ...prev, selectedPersonId: personId }),
      });
    },
    [navigate],
  );

  const closeInspector = useCallback(() => {
    void navigate({
      search: (prev) => ({ ...prev, selectedPersonId: undefined }),
    });
  }, [navigate]);

  const isLinkOnPath = useCallback(
    (link: ForceLink): boolean => {
      if (!hasActivePath) return false;
      const src =
        typeof link.source === "string"
          ? link.source
          : (link.source as ForceNode).id;
      const dst =
        typeof link.target === "string"
          ? link.target
          : (link.target as ForceNode).id;
      const key = src < dst ? `${src}:${dst}` : `${dst}:${src}`;
      return highlightedPairKeys.has(key);
    },
    [hasActivePath, highlightedPairKeys],
  );

  const paintNode = useCallback(
    (node: ForceNode, ctx: CanvasRenderingContext2D, globalScale: number) => {
      const x = node.x ?? 0;
      const y = node.y ?? 0;
      const person = node.nodeData.person;
      const degreeBoost = Math.min(node.nodeData.degree, 8) * 0.9;
      const radius = (person.is_self ? 11 : 7.5) + degreeBoost;
      const isSelected = search.selectedPersonId === person.id;
      const onPath = highlightedNodeIds.has(person.id);
      const dimmed = hasActivePath && !onPath;

      ctx.save();
      ctx.globalAlpha = dimmed ? 0.22 : 1;

      // Selection or active path halo
      if (isSelected || onPath) {
        ctx.beginPath();
        ctx.arc(x, y, radius + 4, 0, 2 * Math.PI);
        ctx.fillStyle = onPath
          ? "rgba(245, 158, 11, 0.28)"
          : "rgba(15, 118, 110, 0.25)";
        ctx.fill();
      }

      // Multi-circle segmented ring
      if (node.ringColors.length > 1) {
        const step = (2 * Math.PI) / node.ringColors.length;
        node.ringColors.forEach((col, i) => {
          ctx.beginPath();
          ctx.arc(x, y, radius + 2, i * step, (i + 1) * step);
          ctx.strokeStyle = col;
          ctx.lineWidth = 2.2 / Math.sqrt(globalScale);
          ctx.stroke();
        });
      }

      // Main circle fill or clipped avatar photo
      const avatarUrl = person.avatar_url;
      let drewPhoto = false;
      if (avatarUrl) {
        let img = avatarImagesRef.current.get(avatarUrl);
        if (!img) {
          img = new Image();
          img.src = avatarUrl;
          avatarImagesRef.current.set(avatarUrl, img);
        }
        if (img.complete && img.naturalWidth > 0) {
          ctx.save();
          ctx.beginPath();
          ctx.arc(x, y, radius, 0, 2 * Math.PI);
          ctx.clip();
          ctx.drawImage(img, x - radius, y - radius, radius * 2, radius * 2);
          ctx.restore();
          drewPhoto = true;
        }
      }

      if (!drewPhoto) {
        ctx.beginPath();
        ctx.arc(x, y, radius, 0, 2 * Math.PI);
        ctx.fillStyle = node.primaryColor;
        ctx.fill();

        // Initials inside node
        const initials = getInitials(person);
        ctx.font = `600 ${Math.max(4.5, radius * 0.72)}px system-ui, sans-serif`;
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.fillStyle = "#ffffff";
        ctx.fillText(initials, x, y + 0.4);
      }

      ctx.beginPath();
      ctx.arc(x, y, radius, 0, 2 * Math.PI);
      ctx.lineWidth = (isSelected ? 2.5 : 1.4) / Math.sqrt(globalScale);
      ctx.strokeStyle = onPath ? "#d97706" : "#ffffff";
      ctx.stroke();

      // Name label underneath
      const label = getFullName(person);
      const fontSize = Math.max(9.5, 11.5 / Math.sqrt(globalScale));
      ctx.font = `${person.is_self || onPath ? "600" : "500"} ${fontSize}px system-ui, sans-serif`;
      ctx.textAlign = "center";
      ctx.textBaseline = "top";
      ctx.fillStyle = "#1c1917";
      ctx.fillText(label, x, y + radius + 3.5);

      ctx.restore();
    },
    [hasActivePath, highlightedNodeIds, search.selectedPersonId],
  );

  return (
    <div className="relative flex flex-1 flex-col overflow-hidden">
      {/* Top Floating Filter Bar */}
      <div className="pointer-events-none absolute top-3 right-3 left-3 z-10 flex flex-col gap-2">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="pointer-events-auto flex flex-wrap items-center gap-2 rounded-lg border border-border bg-card/95 px-2.5 py-1.5 shadow-sm backdrop-blur">
            <label className="flex items-center gap-1.5 text-xs font-medium text-foreground cursor-pointer">
              <input
                type="checkbox"
                checked={includeFamily}
                onChange={(e) =>
                  void navigate({
                    search: (prev) => ({
                      ...prev,
                      includeFamily: e.target.checked,
                    }),
                  })
                }
                className="h-3.5 w-3.5 rounded accent-primary"
              />
              Family links
            </label>

            <div className="h-4 w-px bg-border" />

            <label className="flex items-center gap-1 text-xs text-muted-foreground">
              Closeness
              <select
                value={search.minCloseness ?? ""}
                onChange={(e) =>
                  void navigate({
                    search: (prev) => ({
                      ...prev,
                      minCloseness: e.target.value
                        ? Number(e.target.value)
                        : undefined,
                    }),
                  })
                }
                className="rounded border border-input bg-card px-1.5 py-0.5 text-xs text-foreground"
              >
                <option value="">Any</option>
                <option value="3">3+</option>
                <option value="4">4+</option>
                <option value="5">5 only</option>
              </select>
            </label>

            <div className="h-4 w-px bg-border" />

            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => setCirclesModalOpen(true)}
            >
              <Tags className="h-3.5 w-3.5" />
              Circles
            </Button>

            <Button
              type="button"
              size="sm"
              variant={pathOpen ? "secondary" : "ghost"}
              onClick={() => setPathOpen((prev) => !prev)}
            >
              <Route className="h-3.5 w-3.5" />
              Find path
            </Button>

            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => fgRef.current?.zoomToFit(350, 60)}
            >
              <Maximize2 className="h-3.5 w-3.5" />
              Fit
            </Button>
          </div>

          <div className="pointer-events-auto flex items-center gap-2">
            {stats && (
              <span className="hidden rounded-lg border border-border bg-card/95 px-2.5 py-1.5 text-xs text-muted-foreground shadow-sm backdrop-blur md:inline-flex md:items-center md:gap-2">
                <Users className="h-3.5 w-3.5" />
                {stats.total_people} people · {stats.total_relationships} ties
                {stats.dating_relationships > 0 && (
                  <span className="inline-flex items-center gap-0.5 text-rose-600">
                    <Heart className="h-3 w-3 fill-rose-500" />
                    {stats.dating_relationships}
                  </span>
                )}
              </span>
            )}
            <Button
              type="button"
              size="sm"
              onClick={() => setAddTieOpen(true)}
            >
              <Plus className="h-3.5 w-3.5" />
              Add tie
            </Button>
          </div>
        </div>

        {/* Circle Filter Pills */}
        {(graph?.circles.length ?? 0) > 0 && (
          <div className="pointer-events-auto flex flex-wrap items-center gap-1.5">
            {graph?.circles.map((circle) => {
              const active = activeCircleIds.includes(circle.id);
              return (
                <button
                  key={circle.id}
                  type="button"
                  onClick={() => toggleCircleFilter(circle.id)}
                  className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium shadow-xs transition-all cursor-pointer ${
                    active
                      ? "border-foreground bg-card text-foreground ring-1 ring-foreground/20"
                      : "border-border bg-card/90 text-muted-foreground hover:text-foreground"
                  }`}
                >
                  <span
                    className="h-2.5 w-2.5 rounded-full"
                    style={{ backgroundColor: circle.color }}
                  />
                  {circle.name}
                  <span className="text-[10px] opacity-70">
                    {circle.member_count}
                  </span>
                </button>
              );
            })}
            {activeCircleIds.length > 0 && (
              <button
                type="button"
                onClick={() =>
                  void navigate({
                    search: (prev) => ({ ...prev, circleIds: undefined }),
                  })
                }
                className="rounded-full bg-muted px-2.5 py-1 text-xs text-muted-foreground hover:text-foreground cursor-pointer"
              >
                Clear circles
              </button>
            )}
          </div>
        )}

        {/* Path Finder Overlay */}
        <PathFinderPanel
          open={pathOpen}
          people={allPeople?.items ?? (graph?.nodes.map((n) => n.person) ?? [])}
          fromId={pathFrom}
          toId={pathTo}
          scope={pathScope}
          result={pathResult}
          isLoading={pathLoading}
          onChangeFrom={setPathFrom}
          onChangeTo={setPathTo}
          onChangeScope={setPathScope}
          onSelectPerson={selectPerson}
          onClear={() => {
            setPathFrom(currentUser?.self_person_id ?? "");
            setPathTo("");
          }}
          onClose={() => setPathOpen(false)}
        />
      </div>

      {/* Legend */}
      <div className="pointer-events-none absolute bottom-3 left-3 z-10 flex items-center gap-3 rounded-lg border border-border bg-card/90 px-3 py-1.5 text-[11px] text-muted-foreground shadow-xs backdrop-blur">
        <span className="flex items-center gap-1.5">
          <span className="h-0.5 w-4 rounded bg-teal-700" />
          Family
        </span>
        <span className="flex items-center gap-1.5">
          <span className="h-0.5 w-4 rounded bg-rose-500" />
          Romantic
        </span>
        <span className="flex items-center gap-1.5">
          <span className="h-0.5 w-4 rounded bg-indigo-500" />
          Social
        </span>
      </div>

      {/* Force Graph Canvas */}
      <div
        ref={containerRef}
        className="h-[calc(100vh-3.5rem)] w-full bg-background"
      >
        {isLoading ? (
          <div className="flex h-full items-center justify-center text-sm text-muted-foreground">
            Loading social web...
          </div>
        ) : error ? (
          <div className="flex h-full items-center justify-center text-sm text-destructive">
            {error.message}
          </div>
        ) : (
          <ForceGraph2D
            ref={fgRef}
            width={dimensions.width}
            height={dimensions.height}
            graphData={forceData}
            backgroundColor="#faf9f6"
            nodeCanvasObject={paintNode}
            nodePointerAreaPaint={(node, color, ctx) => {
              const x = node.x ?? 0;
              const y = node.y ?? 0;
              ctx.fillStyle = color;
              ctx.beginPath();
              ctx.arc(x, y, 16, 0, 2 * Math.PI);
              ctx.fill();
            }}
            onNodeClick={(node) => selectPerson(node.id)}
            onBackgroundClick={closeInspector}
            linkColor={(link) => {
              const fl = link as ForceLink;
              if (isLinkOnPath(fl)) return "#f59e0b";
              if (hasActivePath) return "rgba(148, 163, 184, 0.2)";
              if (fl.edgeData.category === "romantic") return "#e11d48";
              if (fl.edgeData.category === "family") return "#0f766e";
              return "#6366f1";
            }}
            linkWidth={(link) => {
              const fl = link as ForceLink;
              if (isLinkOnPath(fl)) return 3.5;
              if (fl.edgeData.category === "romantic") return 2.4;
              const closeness = fl.edgeData.closeness ?? 3;
              return 0.9 + closeness * 0.38;
            }}
            linkLineDash={(link) => {
              const fl = link as ForceLink;
              if (
                fl.edgeData.relation_type === "ex_partner" ||
                fl.edgeData.relation_type === "divorced" ||
                fl.edgeData.relation_type === "separated"
              ) {
                return [4, 4];
              }
              return null;
            }}
            linkDirectionalParticles={(link) =>
              isLinkOnPath(link as ForceLink) ? 3 : 0
            }
            linkDirectionalParticleWidth={3.5}
            linkDirectionalParticleColor={() => "#d97706"}
            linkLabel={(link) => {
              const e = (link as ForceLink).edgeData;
              return e.how_we_met ? `${e.label} (${e.how_we_met})` : e.label;
            }}
            cooldownTicks={100}
          />
        )}
      </div>

      <PersonInspectorDrawer
        personId={search.selectedPersonId}
        onClose={closeInspector}
        onSelectPerson={selectPerson}
        onFocusTree={(pid) =>
          void navigate({
            to: "/tree",
            search: { rootPersonId: pid, selectedPersonId: pid },
          })
        }
      />

      <AddRelationshipModal
        key={`web-add-${String(addTieOpen)}`}
        open={addTieOpen}
        onClose={() => setAddTieOpen(false)}
        onSuccess={(pid) => selectPerson(pid)}
      />

      <ManageCirclesModal
        open={circlesModalOpen}
        onClose={() => setCirclesModalOpen(false)}
      />
    </div>
  );
}
