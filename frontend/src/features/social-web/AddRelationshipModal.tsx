import { Heart, Users, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Person, SocialRelationType } from "@/api/client";
import { useCreatePerson, usePeopleList } from "@/api/people";
import { useCreateRelationship } from "@/api/social";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { getFullName } from "@/lib/person";
import {
  isRomanticRelation,
  SOCIAL_RELATION_OPTIONS,
} from "@/lib/relationship";

interface AddRelationshipModalProps {
  open: boolean;
  anchorPerson?: {
    id: string;
    first_name: string;
    last_name?: string | null;
  } | null;
  initialRelationType?: SocialRelationType;
  onClose: () => void;
  onSuccess?: (targetPersonId: string) => void;
}

export function AddRelationshipModal({
  open,
  anchorPerson,
  initialRelationType = "friend",
  onClose,
  onSuccess,
}: AddRelationshipModalProps) {
  const createPerson = useCreatePerson();
  const createRelationship = useCreateRelationship();

  const [personAId, setPersonAId] = useState(anchorPerson?.id ?? "");
  const [relationType, setRelationType] =
    useState<SocialRelationType>(initialRelationType);
  const [customLabel, setCustomLabel] = useState("");
  const [mode, setMode] = useState<"existing" | "new">("existing");
  const [search, setSearch] = useState("");
  const [targetPersonId, setTargetPersonId] = useState("");

  // New person fields when creating inline
  const [newFirstName, setNewFirstName] = useState("");
  const [newLastName, setNewLastName] = useState("");
  const [newGender, setNewGender] = useState("");

  // Relationship metadata
  const [closeness, setCloseness] = useState<number>(
    isRomanticRelation(initialRelationType) ? 5 : 4,
  );
  const [howWeMet, setHowWeMet] = useState("");
  const [sinceDate, setSinceDate] = useState("");
  const [endDate, setEndDate] = useState("");
  const [notes, setNotes] = useState("");

  const { data: peopleData } = usePeopleList({ q: search, limit: 100 }, open);
  const { data: allPeopleData } = usePeopleList(
    { limit: 100 },
    open && !anchorPerson,
  );

  if (!open) return null;

  const effectivePersonAId = anchorPerson?.id ?? personAId;
  const candidateTargets = (peopleData?.items ?? []).filter(
    (p) => p.id !== effectivePersonAId,
  );
  const allPeople = allPeopleData?.items ?? [];

  const isBusy = createPerson.isPending || createRelationship.isPending;
  const errorMsg = createPerson.error?.message ?? createRelationship.error?.message;

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!effectivePersonAId) return;

    try {
      let personBId = targetPersonId;
      if (mode === "new") {
        const created: Person = await createPerson.mutateAsync({
          first_name: newFirstName,
          last_name: newLastName || null,
          gender: newGender || null,
          is_living: true,
        });
        personBId = created.id;
      }

      if (!personBId) return;

      await createRelationship.mutateAsync({
        person_a_id: effectivePersonAId,
        person_b_id: personBId,
        relation_type: relationType,
        custom_label: relationType === "custom" ? customLabel : null,
        closeness,
        how_we_met: howWeMet || null,
        since_date: sinceDate || null,
        end_date: endDate || null,
        notes: notes || null,
      });

      onSuccess?.(personBId);
      onClose();
    } catch {
      // Error surfaced via mutation state
    }
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="add-rel-title"
    >
      <div className="max-h-[90vh] w-full max-w-md overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <div className="flex items-center gap-2">
            {isRomanticRelation(relationType) ? (
              <Heart className="h-4 w-4 text-rose-500" />
            ) : (
              <Users className="h-4 w-4 text-primary" />
            )}
            <div>
              <h2
                id="add-rel-title"
                className="text-base font-semibold text-foreground"
              >
                {anchorPerson
                  ? `Add tie for ${getFullName(anchorPerson)}`
                  : "Add social or romantic tie"}
              </h2>
              <p className="text-xs text-muted-foreground">
                Boyfriend/girlfriend, friends, colleagues, mentors, and more.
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

        <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4 p-5">
          {errorMsg && (
            <div
              role="alert"
              className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
            >
              {errorMsg}
            </div>
          )}

          {!anchorPerson && (
            <div className="space-y-1.5">
              <Label htmlFor="rel-person-a">Person *</Label>
              <select
                id="rel-person-a"
                required
                value={personAId}
                onChange={(e) => setPersonAId(e.target.value)}
                className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
              >
                <option value="">Select person...</option>
                {allPeople.map((p) => (
                  <option key={p.id} value={p.id}>
                    {getFullName(p)} {p.is_self ? "(You)" : ""}
                  </option>
                ))}
              </select>
            </div>
          )}

          <div className="space-y-1.5">
            <Label htmlFor="rel-type">Relationship type</Label>
            <select
              id="rel-type"
              value={relationType}
              onChange={(e) => {
                const next = e.target.value as SocialRelationType;
                setRelationType(next);
                if (isRomanticRelation(next)) setCloseness(5);
              }}
              className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
            >
              <optgroup label="Romantic">
                {SOCIAL_RELATION_OPTIONS.filter(
                  (o) => o.group === "Romantic",
                ).map((o) => (
                  <option key={o.value} value={o.value}>
                    {o.label}
                  </option>
                ))}
              </optgroup>
              <optgroup label="Social">
                {SOCIAL_RELATION_OPTIONS.filter((o) => o.group === "Social").map(
                  (o) => (
                    <option key={o.value} value={o.value}>
                      {o.label}
                    </option>
                  ),
                )}
              </optgroup>
            </select>
          </div>

          {relationType === "custom" && (
            <div className="space-y-1.5">
              <Label htmlFor="rel-custom">Custom label *</Label>
              <Input
                id="rel-custom"
                required
                placeholder="e.g., Running partner, Roommate"
                value={customLabel}
                onChange={(e) => setCustomLabel(e.target.value)}
              />
            </div>
          )}

          <div className="flex rounded-lg bg-muted p-1 text-xs font-medium">
            <button
              type="button"
              onClick={() => setMode("existing")}
              className={`flex-1 rounded-md py-1.5 transition-colors cursor-pointer ${
                mode === "existing"
                  ? "bg-card text-foreground shadow-xs"
                  : "text-muted-foreground"
              }`}
            >
              Link existing person
            </button>
            <button
              type="button"
              onClick={() => setMode("new")}
              className={`flex-1 rounded-md py-1.5 transition-colors cursor-pointer ${
                mode === "new"
                  ? "bg-card text-foreground shadow-xs"
                  : "text-muted-foreground"
              }`}
            >
              Create new person
            </button>
          </div>

          {mode === "existing" ? (
            <div className="space-y-2">
              <Label htmlFor="rel-search">Connected person *</Label>
              <Input
                id="rel-search"
                placeholder="Search by name..."
                value={search}
                onChange={(e) => setSearch(e.target.value)}
              />
              <div className="max-h-40 divide-y divide-border overflow-y-auto rounded-md border border-input">
                {candidateTargets.length === 0 ? (
                  <p className="p-3 text-center text-xs text-muted-foreground">
                    No matching people found. Switch to &ldquo;Create new
                    person&rdquo; to add one.
                  </p>
                ) : (
                  candidateTargets.map((p) => (
                    <button
                      key={p.id}
                      type="button"
                      onClick={() => setTargetPersonId(p.id)}
                      className={`flex w-full items-center justify-between px-3 py-2 text-left text-sm cursor-pointer ${
                        targetPersonId === p.id
                          ? "bg-accent font-medium text-accent-foreground"
                          : "hover:bg-muted"
                      }`}
                    >
                      <span>{getFullName(p)}</span>
                      {p.gender && (
                        <span className="text-xs capitalize text-muted-foreground">
                          {p.gender.replace("_", " ")}
                        </span>
                      )}
                    </button>
                  ))
                )}
              </div>
            </div>
          ) : (
            <div className="space-y-3">
              <div className="grid grid-cols-2 gap-3">
                <div className="space-y-1">
                  <Label htmlFor="rel-new-first">First name *</Label>
                  <Input
                    id="rel-new-first"
                    required
                    value={newFirstName}
                    onChange={(e) => setNewFirstName(e.target.value)}
                  />
                </div>
                <div className="space-y-1">
                  <Label htmlFor="rel-new-last">Last name</Label>
                  <Input
                    id="rel-new-last"
                    value={newLastName}
                    onChange={(e) => setNewLastName(e.target.value)}
                  />
                </div>
              </div>
              <div className="space-y-1">
                <Label htmlFor="rel-new-gender">
                  Gender{" "}
                  {isRomanticRelation(relationType) && (
                    <span className="font-normal text-muted-foreground">
                      (used for Boyfriend / Girlfriend label)
                    </span>
                  )}
                </Label>
                <select
                  id="rel-new-gender"
                  value={newGender}
                  onChange={(e) => setNewGender(e.target.value)}
                  className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
                >
                  <option value="">Unspecified (Partner)</option>
                  <option value="female">Female</option>
                  <option value="male">Male</option>
                  <option value="non_binary">Non-binary</option>
                  <option value="other">Other</option>
                </select>
              </div>
            </div>
          )}

          {/* Closeness */}
          <div className="space-y-1.5">
            <Label>Closeness ({closeness}/5)</Label>
            <div className="grid grid-cols-5 gap-1.5">
              {[1, 2, 3, 4, 5].map((n) => (
                <button
                  key={n}
                  type="button"
                  onClick={() => setCloseness(n)}
                  className={`rounded-md border py-1.5 text-xs font-medium transition-colors cursor-pointer ${
                    closeness === n
                      ? "border-primary bg-accent text-accent-foreground"
                      : "border-input bg-card text-muted-foreground hover:bg-muted"
                  }`}
                >
                  {n}
                </button>
              ))}
            </div>
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="rel-met">How you met</Label>
            <Input
              id="rel-met"
              placeholder="e.g., University orientation, Coffee shop in Penang"
              value={howWeMet}
              onChange={(e) => setHowWeMet(e.target.value)}
            />
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div className="space-y-1">
              <Label htmlFor="rel-since">Since</Label>
              <Input
                id="rel-since"
                type="date"
                value={sinceDate}
                onChange={(e) => setSinceDate(e.target.value)}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor="rel-end">Ended (optional)</Label>
              <Input
                id="rel-end"
                type="date"
                value={endDate}
                onChange={(e) => setEndDate(e.target.value)}
              />
            </div>
          </div>

          <div className="space-y-1">
            <Label htmlFor="rel-notes">Notes</Label>
            <textarea
              id="rel-notes"
              rows={2}
              value={notes}
              onChange={(e) => setNotes(e.target.value)}
              className="flex w-full rounded-md border border-input bg-card px-3 py-2 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            />
          </div>

          <div className="flex justify-end gap-2 pt-2">
            <Button type="button" variant="outline" onClick={onClose}>
              Cancel
            </Button>
            <Button
              type="submit"
              disabled={
                isBusy ||
                !effectivePersonAId ||
                (mode === "existing" && !targetPersonId)
              }
            >
              {isBusy ? "Saving..." : "Add tie"}
            </Button>
          </div>
        </form>
      </div>
    </div>
  );
}
