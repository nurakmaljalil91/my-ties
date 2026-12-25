import { X } from "lucide-react";
import { useState, type FormEvent } from "react";
import type {
  ChildRelationshipKind,
  Person,
  QuickFamilyRelation,
  UnionRecord,
  UnionType,
} from "@/api/client";
import { usePeopleList, useQuickFamily } from "@/api/people";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { formatUnionType, getFullName } from "@/lib/person";

interface QuickFamilyModalProps {
  anchor: { id: string; first_name: string; last_name?: string | null } | null;
  initialRelation: QuickFamilyRelation;
  anchorUnions?: UnionRecord[];
  onClose: () => void;
  onSuccess?: (person: Person) => void;
}

const RELATION_LABELS: Record<QuickFamilyRelation, string> = {
  parent: "Parent",
  partner: "Partner / Spouse",
  child: "Child",
  sibling: "Sibling",
};

export function QuickFamilyModal({
  anchor,
  initialRelation,
  anchorUnions = [],
  onClose,
  onSuccess,
}: QuickFamilyModalProps) {
  const quickFamily = useQuickFamily();
  const [relation, setRelation] =
    useState<QuickFamilyRelation>(initialRelation);
  const [mode, setMode] = useState<"new" | "existing">("new");
  const [existingSearch, setExistingSearch] = useState("");
  const [existingPersonId, setExistingPersonId] = useState("");
  const [firstName, setFirstName] = useState("");
  const [lastName, setLastName] = useState(anchor?.last_name ?? "");
  const [gender, setGender] = useState("");
  const [birthDate, setBirthDate] = useState("");
  const [isLiving, setIsLiving] = useState(true);
  const [deathDate, setDeathDate] = useState("");
  const [unionType, setUnionType] = useState<UnionType>("marriage");
  const [relationshipKind, setRelationshipKind] =
    useState<ChildRelationshipKind>("biological");
  const [selectedUnionId, setSelectedUnionId] = useState(
    anchorUnions[0]?.id ?? "",
  );

  const { data: peopleList } = usePeopleList(
    { q: existingSearch, limit: 50 },
    Boolean(anchor && mode === "existing"),
  );

  if (!anchor) return null;

  const anchorName = getFullName(anchor);
  const candidatePeople = (peopleList?.items ?? []).filter(
    (p) => p.id !== anchor.id,
  );

  function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!anchor) return;

    quickFamily.mutate(
      {
        anchorId: anchor.id,
        payload: {
          relation,
          existing_person_id: mode === "existing" ? existingPersonId : null,
          person:
            mode === "new"
              ? {
                  first_name: firstName,
                  last_name: lastName || null,
                  gender: gender || null,
                  birth_date: birthDate || null,
                  birth_date_precision: birthDate ? "exact" : "unknown",
                  is_living: isLiving,
                  death_date: !isLiving && deathDate ? deathDate : null,
                  death_date_precision:
                    !isLiving && deathDate ? "exact" : "unknown",
                }
              : null,
          union_id:
            relation === "child" && selectedUnionId ? selectedUnionId : null,
          union_type:
            relation === "partner" || relation === "parent" ? unionType : null,
          relationship_kind: relation !== "partner" ? relationshipKind : null,
        },
      },
      {
        onSuccess: (res) => {
          onSuccess?.(res.person);
          onClose();
        },
      },
    );
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="quick-family-title"
    >
      <div className="max-h-[90vh] w-full max-w-md overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <div>
            <h2
              id="quick-family-title"
              className="text-base font-semibold text-foreground"
            >
              Add family member for {anchorName}
            </h2>
            <p className="text-xs text-muted-foreground">
              Create a new person or link someone already in your graph.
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

        <form onSubmit={handleSubmit} className="space-y-4 p-5">
          {quickFamily.error && (
            <div
              role="alert"
              className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
            >
              {quickFamily.error.message}
            </div>
          )}

          <div className="space-y-1.5">
            <Label>Relationship to {anchor.first_name}</Label>
            <div className="grid grid-cols-4 gap-1.5">
              {(
                ["parent", "partner", "child", "sibling"] as QuickFamilyRelation[]
              ).map((rel) => (
                <button
                  key={rel}
                  type="button"
                  onClick={() => setRelation(rel)}
                  className={`rounded-md border px-2 py-1.5 text-xs font-medium transition-colors cursor-pointer ${
                    relation === rel
                      ? "border-primary bg-accent text-accent-foreground"
                      : "border-input bg-card text-muted-foreground hover:bg-muted"
                  }`}
                >
                  {RELATION_LABELS[rel].split(" ")[0]}
                </button>
              ))}
            </div>
          </div>

          <div className="flex rounded-lg bg-muted p-1 text-xs font-medium">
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
          </div>

          {mode === "new" ? (
            <div className="space-y-3">
              <div className="grid grid-cols-2 gap-3">
                <div className="space-y-1.5">
                  <Label htmlFor="qf-first">First name *</Label>
                  <Input
                    id="qf-first"
                    required
                    autoFocus
                    value={firstName}
                    onChange={(e) => setFirstName(e.target.value)}
                  />
                </div>
                <div className="space-y-1.5">
                  <Label htmlFor="qf-last">Last name</Label>
                  <Input
                    id="qf-last"
                    value={lastName}
                    onChange={(e) => setLastName(e.target.value)}
                  />
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div className="space-y-1.5">
                  <Label htmlFor="qf-gender">Gender</Label>
                  <select
                    id="qf-gender"
                    value={gender}
                    onChange={(e) => setGender(e.target.value)}
                    className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
                  >
                    <option value="">Unspecified</option>
                    <option value="female">Female</option>
                    <option value="male">Male</option>
                    <option value="non_binary">Non-binary</option>
                    <option value="other">Other</option>
                  </select>
                </div>
                <div className="space-y-1.5">
                  <Label htmlFor="qf-birth">Birth date</Label>
                  <Input
                    id="qf-birth"
                    type="date"
                    value={birthDate}
                    onChange={(e) => setBirthDate(e.target.value)}
                  />
                </div>
              </div>

              <div className="flex items-center gap-2">
                <input
                  id="qf-living"
                  type="checkbox"
                  checked={isLiving}
                  onChange={(e) => {
                    setIsLiving(e.target.checked);
                    if (e.target.checked) setDeathDate("");
                  }}
                  className="h-4 w-4 rounded border-input accent-primary"
                />
                <Label htmlFor="qf-living">Living</Label>
              </div>

              {!isLiving && (
                <div className="space-y-1.5">
                  <Label htmlFor="qf-death">Death date</Label>
                  <Input
                    id="qf-death"
                    type="date"
                    value={deathDate}
                    onChange={(e) => setDeathDate(e.target.value)}
                  />
                </div>
              )}
            </div>
          ) : (
            <div className="space-y-2">
              <Label htmlFor="qf-search">Find person</Label>
              <Input
                id="qf-search"
                placeholder="Filter by name..."
                value={existingSearch}
                onChange={(e) => setExistingSearch(e.target.value)}
              />
              <div className="max-h-44 overflow-y-auto rounded-md border border-input divide-y divide-border">
                {candidatePeople.length === 0 ? (
                  <p className="p-3 text-center text-xs text-muted-foreground">
                    No matching people found.
                  </p>
                ) : (
                  candidatePeople.map((p) => (
                    <button
                      key={p.id}
                      type="button"
                      onClick={() => setExistingPersonId(p.id)}
                      className={`flex w-full items-center justify-between px-3 py-2 text-left text-sm transition-colors cursor-pointer ${
                        existingPersonId === p.id
                          ? "bg-accent text-accent-foreground font-medium"
                          : "hover:bg-muted"
                      }`}
                    >
                      <span>{getFullName(p)}</span>
                      {p.birth_date && (
                        <span className="text-xs text-muted-foreground">
                          b. {p.birth_date.slice(0, 4)}
                        </span>
                      )}
                    </button>
                  ))
                )}
              </div>
            </div>
          )}

          {(relation === "partner" || relation === "parent") && (
            <div className="space-y-1.5">
              <Label htmlFor="qf-union-type">Union type</Label>
              <select
                id="qf-union-type"
                value={unionType}
                onChange={(e) => setUnionType(e.target.value as UnionType)}
                className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
              >
                <option value="marriage">Married</option>
                <option value="engaged">Engaged</option>
                <option value="partnership">Partnership</option>
                <option value="divorced">Divorced</option>
                <option value="separated">Separated</option>
                <option value="widowed">Widowed</option>
                <option value="other">Other</option>
              </select>
            </div>
          )}

          {relation === "child" && anchorUnions.length > 1 && (
            <div className="space-y-1.5">
              <Label htmlFor="qf-union-select">Under union</Label>
              <select
                id="qf-union-select"
                value={selectedUnionId}
                onChange={(e) => setSelectedUnionId(e.target.value)}
                className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
              >
                {anchorUnions.map((u, idx) => (
                  <option key={u.id} value={u.id}>
                    Union #{idx + 1} ({formatUnionType(u.union_type)})
                  </option>
                ))}
              </select>
            </div>
          )}

          {relation !== "partner" && (
            <div className="space-y-1.5">
              <Label htmlFor="qf-child-kind">Parent–child kind</Label>
              <select
                id="qf-child-kind"
                value={relationshipKind}
                onChange={(e) =>
                  setRelationshipKind(e.target.value as ChildRelationshipKind)
                }
                className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
              >
                <option value="biological">Biological</option>
                <option value="adopted">Adopted</option>
                <option value="step">Step</option>
                <option value="foster">Foster</option>
                <option value="guardian">Guardian</option>
              </select>
            </div>
          )}

          <div className="flex justify-end gap-2 pt-2">
            <Button type="button" variant="outline" onClick={onClose}>
              Cancel
            </Button>
            <Button
              type="submit"
              disabled={
                quickFamily.isPending ||
                (mode === "existing" && !existingPersonId)
              }
            >
              {quickFamily.isPending
                ? "Linking..."
                : `Add ${RELATION_LABELS[relation].split(" ")[0].toLowerCase()}`}
            </Button>
          </div>
        </form>
      </div>
    </div>
  );
}
