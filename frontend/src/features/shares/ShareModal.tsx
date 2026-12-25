import {
  Check,
  Copy,
  ExternalLink,
  MessageSquarePlus,
  Plus,
  Share2,
  ShieldCheck,
  Trash2,
  X,
} from "lucide-react";
import { useState, type FormEvent } from "react";
import { useCurrentUser } from "@/api/auth";
import type { ShareScope } from "@/api/client";
import { usePeopleList } from "@/api/people";
import {
  useApproveContribution,
  useCreateShareLink,
  useDismissContribution,
  useRevokeShareLink,
  useShareContributions,
  useShareLinks,
} from "@/api/shares";
import { useCircles } from "@/api/social";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { getFullName } from "@/lib/person";

interface ShareModalProps {
  open: boolean;
  onClose: () => void;
}

export function ShareModal({ open, onClose }: ShareModalProps) {
  const { data: user } = useCurrentUser();
  const { data: shares = [] } = useShareLinks(open);
  const { data: peopleData } = usePeopleList({ limit: 200 }, open);
  const { data: circles = [] } = useCircles();
  const createShare = useCreateShareLink();
  const revokeShare = useRevokeShareLink();

  const [title, setTitle] = useState("");
  const [scope, setScope] = useState<ShareScope>("family_branch");
  const [rootPersonId, setRootPersonId] = useState("");
  const [circleId, setCircleId] = useState("");
  const [upDepth, setUpDepth] = useState(3);
  const [downDepth, setDownDepth] = useState(3);
  const [includeDates, setIncludeDates] = useState(true);
  const [allowContributions, setAllowContributions] = useState(true);
  const [expiresInDays, setExpiresInDays] = useState<string>("30");
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [expandedShareId, setExpandedShareId] = useState<string | null>(null);

  if (!open) return null;

  const people = peopleData?.items ?? [];
  const effectiveRootId = rootPersonId || user?.self_person_id || people[0]?.id || "";
  const effectiveCircleId = circleId || circles[0]?.id || "";

  function handleCreate(e: FormEvent) {
    e.preventDefault();
    createShare.mutate(
      {
        title,
        scope,
        root_person_id: scope === "family_branch" ? effectiveRootId : null,
        circle_id: scope === "circle" ? effectiveCircleId : null,
        up_depth: scope === "family_branch" ? upDepth : null,
        down_depth: scope === "family_branch" ? downDepth : null,
        include_dates: includeDates,
        allow_contributions: allowContributions,
        expires_in_days: expiresInDays ? Number(expiresInDays) : null,
      },
      {
        onSuccess: () => {
          setTitle("");
        },
      },
    );
  }

  function copyShareUrl(id: string, token: string) {
    const url = `${window.location.origin}/share/${token}`;
    void navigator.clipboard.writeText(url);
    setCopiedId(id);
    window.setTimeout(() => setCopiedId(null), 1800);
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="share-modal-title"
    >
      <div className="max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <div className="flex items-center gap-2">
            <Share2 className="h-4 w-4 text-primary" />
            <div>
              <h2
                id="share-modal-title"
                className="text-base font-semibold text-foreground"
              >
                Share &amp; Collaborate
              </h2>
              <p className="text-xs text-muted-foreground">
                Create privacy-stripped read-only links and review family
                suggestions.
              </p>
            </div>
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
          <div className="flex items-start gap-2 rounded-lg border border-primary/20 bg-accent/60 p-3 text-xs text-accent-foreground">
            <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-primary" />
            <p>
              Private notes, bios, contact info (email/phone/social), and
              &ldquo;how we met&rdquo; details are always stripped from shared
              views. Revoke any link anytime.
            </p>
          </div>

          {/* Create Share Form */}
          <form
            onSubmit={handleCreate}
            className="space-y-3 rounded-lg border border-border bg-muted/25 p-4"
          >
            {createShare.error && (
              <p className="text-xs text-destructive">
                {createShare.error.message}
              </p>
            )}

            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div className="space-y-1">
                <Label htmlFor="share-title">Link title *</Label>
                <Input
                  id="share-title"
                  required
                  placeholder="e.g., Maternal Family Tree"
                  value={title}
                  onChange={(e) => setTitle(e.target.value)}
                />
              </div>

              <div className="space-y-1">
                <Label htmlFor="share-scope">Scope</Label>
                <select
                  id="share-scope"
                  value={scope}
                  onChange={(e) => setScope(e.target.value as ShareScope)}
                  className="flex h-10 w-full rounded-md border border-input bg-card px-3 text-sm"
                >
                  <option value="family_branch">Family Branch</option>
                  <option value="circle" disabled={circles.length === 0}>
                    Circle {circles.length === 0 ? "(create a circle first)" : ""}
                  </option>
                </select>
              </div>
            </div>

            {scope === "family_branch" ? (
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                <div className="space-y-1 sm:col-span-2">
                  <Label htmlFor="share-root">Anchor person</Label>
                  <select
                    id="share-root"
                    value={effectiveRootId}
                    onChange={(e) => setRootPersonId(e.target.value)}
                    className="flex h-10 w-full rounded-md border border-input bg-card px-3 text-sm"
                  >
                    {people.map((p) => (
                      <option key={p.id} value={p.id}>
                        {getFullName(p)} {p.is_self ? "(You)" : ""}
                      </option>
                    ))}
                  </select>
                </div>
                <div className="grid grid-cols-2 gap-2">
                  <div className="space-y-1">
                    <Label htmlFor="share-up">Up</Label>
                    <Input
                      id="share-up"
                      type="number"
                      min={0}
                      max={10}
                      value={upDepth}
                      onChange={(e) => setUpDepth(Number(e.target.value))}
                    />
                  </div>
                  <div className="space-y-1">
                    <Label htmlFor="share-down">Down</Label>
                    <Input
                      id="share-down"
                      type="number"
                      min={0}
                      max={10}
                      value={downDepth}
                      onChange={(e) => setDownDepth(Number(e.target.value))}
                    />
                  </div>
                </div>
              </div>
            ) : (
              <div className="space-y-1">
                <Label htmlFor="share-circle">Circle to share</Label>
                <select
                  id="share-circle"
                  value={effectiveCircleId}
                  onChange={(e) => setCircleId(e.target.value)}
                  className="flex h-10 w-full rounded-md border border-input bg-card px-3 text-sm"
                >
                  {circles.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name} ({c.member_count} members)
                    </option>
                  ))}
                </select>
              </div>
            )}

            <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
              <div className="flex flex-wrap items-center gap-4 text-xs">
                <label className="flex items-center gap-1.5 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={includeDates}
                    onChange={(e) => setIncludeDates(e.target.checked)}
                    className="h-3.5 w-3.5 rounded accent-primary"
                  />
                  Show birth/death dates
                </label>

                <label className="flex items-center gap-1.5 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={allowContributions}
                    onChange={(e) => setAllowContributions(e.target.checked)}
                    className="h-3.5 w-3.5 rounded accent-primary"
                  />
                  Allow family suggestions
                </label>

                <label className="flex items-center gap-1.5 text-muted-foreground">
                  Expires
                  <select
                    value={expiresInDays}
                    onChange={(e) => setExpiresInDays(e.target.value)}
                    className="rounded border border-input bg-card px-1.5 py-0.5 text-foreground"
                  >
                    <option value="">Never</option>
                    <option value="7">7 days</option>
                    <option value="30">30 days</option>
                    <option value="365">1 year</option>
                  </select>
                </label>
              </div>

              <Button
                type="submit"
                size="sm"
                disabled={
                  createShare.isPending ||
                  (scope === "family_branch" && !effectiveRootId) ||
                  (scope === "circle" && !effectiveCircleId)
                }
              >
                <Plus className="h-3.5 w-3.5" />
                Create link
              </Button>
            </div>
          </form>

          {/* Active Share Links */}
          <div className="space-y-2.5">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              Active Share Links ({shares.length})
            </h3>
            {shares.length === 0 ? (
              <p className="py-4 text-center text-xs text-muted-foreground">
                No active share links yet.
              </p>
            ) : (
              <div className="space-y-2">
                {shares.map((link) => {
                  const isExpanded = expandedShareId === link.id;
                  return (
                    <div
                      key={link.id}
                      className="rounded-lg border border-border bg-card p-3"
                    >
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="truncate text-sm font-medium text-foreground">
                              {link.title}
                            </span>
                            <span className="rounded bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground">
                              {link.scope === "family_branch"
                                ? "Family Branch"
                                : "Circle"}
                            </span>
                            {link.pending_contributions > 0 && (
                              <span className="rounded-full bg-amber-500/15 px-2 py-0.5 text-[10px] font-semibold text-amber-800">
                                {link.pending_contributions} pending
                              </span>
                            )}
                          </div>
                          <p className="mt-0.5 text-xs text-muted-foreground">
                            {link.include_dates ? "Dates visible" : "Dates hidden"}{" "}
                            ·{" "}
                            {link.allow_contributions
                              ? "Suggestions enabled"
                              : "View only"}
                            {link.expires_at
                              ? ` · Expires ${link.expires_at.slice(0, 10)}`
                              : ""}
                          </p>
                        </div>

                        <div className="flex items-center gap-1.5">
                          {link.allow_contributions && (
                            <Button
                              type="button"
                              size="sm"
                              variant={isExpanded ? "secondary" : "outline"}
                              onClick={() =>
                                setExpandedShareId(isExpanded ? null : link.id)
                              }
                            >
                              <MessageSquarePlus className="h-3.5 w-3.5" />
                              Review
                            </Button>
                          )}

                          <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={() => copyShareUrl(link.id, link.token)}
                          >
                            {copiedId === link.id ? (
                              <>
                                <Check className="h-3.5 w-3.5 text-primary" />
                                Copied
                              </>
                            ) : (
                              <>
                                <Copy className="h-3.5 w-3.5" />
                                Copy
                              </>
                            )}
                          </Button>

                          <a
                            href={`/share/${link.token}`}
                            target="_blank"
                            rel="noreferrer"
                            title="Open shared view in new tab"
                            className="inline-flex h-8 items-center justify-center rounded-md border border-input bg-card px-2 text-muted-foreground hover:bg-accent hover:text-foreground"
                          >
                            <ExternalLink className="h-3.5 w-3.5" />
                          </a>

                          <Button
                            type="button"
                            size="sm"
                            variant="ghost"
                            title="Revoke link"
                            className="text-destructive hover:bg-destructive/10 hover:text-destructive"
                            onClick={() => revokeShare.mutate(link.id)}
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </Button>
                        </div>
                      </div>

                      {isExpanded && <ContributionsReviewList shareId={link.id} />}
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

function ContributionsReviewList({ shareId }: { shareId: string }) {
  const { data: items = [], isLoading } = useShareContributions(shareId);
  const approve = useApproveContribution();
  const dismiss = useDismissContribution();

  if (isLoading) {
    return (
      <p className="mt-3 border-t border-border pt-3 text-xs text-muted-foreground">
        Loading suggestions...
      </p>
    );
  }

  if (items.length === 0) {
    return (
      <p className="mt-3 border-t border-border pt-3 text-xs text-muted-foreground">
        No family suggestions submitted via this link yet.
      </p>
    );
  }

  return (
    <div className="mt-3 space-y-2 border-t border-border pt-3">
      {approve.error && (
        <p className="text-xs text-destructive">{approve.error.message}</p>
      )}
      {items.map((item) => (
        <div
          key={item.id}
          className="flex flex-wrap items-start justify-between gap-2 rounded-md border border-border bg-muted/20 p-2.5 text-xs"
        >
          <div className="space-y-0.5">
            <div className="flex items-center gap-2">
              <span className="font-semibold text-foreground">
                From {item.contributor_name}
              </span>
              <span
                className={`rounded px-1.5 py-0.5 text-[10px] font-medium capitalize ${
                  item.status === "pending"
                    ? "bg-amber-500/15 text-amber-800"
                    : item.status === "approved"
                      ? "bg-primary/15 text-primary"
                      : "bg-muted text-muted-foreground"
                }`}
              >
                {item.status}
              </span>
            </div>
            {item.proposed_first_name && (
              <p className="text-foreground">
                Proposed{" "}
                <span className="font-medium">
                  {item.relation ? `${item.relation}: ` : "person: "}
                  {[item.proposed_first_name, item.proposed_last_name]
                    .filter(Boolean)
                    .join(" ")}
                </span>
                {item.proposed_birth_date
                  ? ` (b. ${item.proposed_birth_date})`
                  : ""}
              </p>
            )}
            <p className="text-muted-foreground">{item.note}</p>
          </div>

          {item.status === "pending" && (
            <div className="flex items-center gap-1.5">
              <Button
                type="button"
                size="sm"
                disabled={approve.isPending}
                onClick={() =>
                  approve.mutate({ shareId, contribId: item.id })
                }
              >
                Approve
              </Button>
              <Button
                type="button"
                size="sm"
                variant="ghost"
                disabled={dismiss.isPending}
                onClick={() =>
                  dismiss.mutate({ shareId, contribId: item.id })
                }
              >
                Dismiss
              </Button>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
