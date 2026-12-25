import {
  Calendar,
  Camera,
  Crosshair,
  Heart,
  Plus,
  Tags,
  Trash2,
  Unlink,
  User,
  Users,
  X,
} from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import type {
  DatePrecision,
  FamilyLinkSummary,
  PersonSummary,
  QuickFamilyRelation,
  SocialLinkSummary,
  SocialRelationType,
} from "@/api/client";
import {
  useDeletePerson,
  useDeleteUnion,
  usePersonDetail,
  useRemoveUnionChild,
  useUpdatePerson,
} from "@/api/people";
import { useDeleteAvatar, useUploadAvatar } from "@/api/phase3";
import {
  useAddCircleMembers,
  useCircles,
  useDeleteRelationship,
  useRemoveCircleMember,
} from "@/api/social";
import { PersonAvatar } from "@/components/PersonAvatar";
import { PersonTimelineTab } from "@/components/PersonTimelineTab";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { QuickFamilyModal } from "@/features/family-tree/QuickFamilyModal";
import { AddRelationshipModal } from "@/features/social-web/AddRelationshipModal";
import {
  formatLifespan,
  formatRelationshipKind,
  formatUnionType,
  getFullName,
} from "@/lib/person";
import {
  formatSocialRelationLabel,
  isRomanticRelation,
} from "@/lib/relationship";

interface PersonInspectorDrawerProps {
  personId: string | undefined;
  onClose: () => void;
  onSelectPerson: (personId: string) => void;
  onFocusTree?: (personId: string) => void;
}

const DATE_PRECISIONS: Array<{ value: DatePrecision; label: string }> = [
  { value: "exact", label: "Exact" },
  { value: "month", label: "Month" },
  { value: "year", label: "Year" },
  { value: "approximate", label: "Approx." },
  { value: "unknown", label: "Unknown" },
];

export function PersonInspectorDrawer({
  personId,
  onClose,
  onSelectPerson,
  onFocusTree,
}: PersonInspectorDrawerProps) {
  const { data: detail, isLoading, error } = usePersonDetail(personId);
  const { data: allCircles = [] } = useCircles();
  const updatePerson = useUpdatePerson();
  const deletePerson = useDeletePerson();
  const removeUnionChild = useRemoveUnionChild();
  const deleteUnion = useDeleteUnion();
  const deleteRelationship = useDeleteRelationship();
  const addCircleMembers = useAddCircleMembers();
  const removeCircleMember = useRemoveCircleMember();
  const uploadAvatar = useUploadAvatar();
  const deleteAvatar = useDeleteAvatar();
  const avatarInputRef = useRef<HTMLInputElement | null>(null);

  const [tab, setTab] = useState<"overview" | "connections" | "timeline">(
    "overview",
  );
  const [quickRelation, setQuickRelation] =
    useState<QuickFamilyRelation | null>(null);
  const [addTieInitialType, setAddTieInitialType] =
    useState<SocialRelationType | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);

  // Editable overview fields
  const [firstName, setFirstName] = useState("");
  const [lastName, setLastName] = useState("");
  const [nickname, setNickname] = useState("");
  const [gender, setGender] = useState("");
  const [birthDate, setBirthDate] = useState("");
  const [birthPrecision, setBirthPrecision] =
    useState<DatePrecision>("unknown");
  const [isLiving, setIsLiving] = useState(true);
  const [deathDate, setDeathDate] = useState("");
  const [deathPrecision, setDeathPrecision] =
    useState<DatePrecision>("unknown");
  const [location, setLocation] = useState("");
  const [occupation, setOccupation] = useState("");
  const [email, setEmail] = useState("");
  const [phone, setPhone] = useState("");
  const [bio, setBio] = useState("");
  const [savedBanner, setSavedBanner] = useState(false);

  const person = detail?.person;

  useEffect(() => {
    if (!person) return;
    setFirstName(person.first_name);
    setLastName(person.last_name ?? "");
    setNickname(person.nickname ?? "");
    setGender(person.gender ?? "");
    setBirthDate(person.birth_date ?? "");
    setBirthPrecision(person.birth_date_precision);
    setIsLiving(person.is_living);
    setDeathDate(person.death_date ?? "");
    setDeathPrecision(person.death_date_precision);
    setLocation(person.location ?? "");
    setOccupation(person.occupation ?? "");
    setEmail(person.contact_info?.email ?? "");
    setPhone(person.contact_info?.phone ?? "");
    setBio(person.bio ?? "");
    setConfirmDelete(false);
    setSavedBanner(false);
  }, [person]);

  if (!personId) return null;

  const romanticTies = (detail?.relationships ?? []).filter((r) =>
    isRomanticRelation(r.relation_type),
  );
  const socialTies = (detail?.relationships ?? []).filter(
    (r) => !isRomanticRelation(r.relation_type),
  );

  const memberCircleIds = new Set((detail?.circles ?? []).map((c) => c.id));
  const availableCircles = allCircles.filter((c) => !memberCircleIds.has(c.id));

  const totalConnections = detail
    ? detail.parents.length +
      detail.partners.length +
      detail.children.length +
      detail.siblings.length +
      detail.relationships.length
    : 0;

  function handleSave(e: FormEvent) {
    e.preventDefault();
    if (!person) return;
    setSavedBanner(false);

    updatePerson.mutate(
      {
        id: person.id,
        payload: {
          first_name: firstName,
          last_name: lastName || null,
          nickname: nickname || null,
          gender: gender || null,
          birth_date: birthDate || null,
          birth_date_precision: birthDate ? birthPrecision : "unknown",
          is_living: isLiving,
          death_date: !isLiving && deathDate ? deathDate : null,
          death_date_precision:
            !isLiving && deathDate ? deathPrecision : "unknown",
          location: location || null,
          occupation: occupation || null,
          bio: bio || null,
          contact_info: {
            email: email || undefined,
            phone: phone || undefined,
            social: person.contact_info?.social ?? {},
          },
        },
      },
      {
        onSuccess: () => {
          setSavedBanner(true);
        },
      },
    );
  }

  function handleDelete() {
    if (!person) return;
    deletePerson.mutate(person.id, {
      onSuccess: () => {
        onClose();
      },
    });
  }

  return (
    <>
      <aside
        aria-label="Person inspector"
        className="fixed top-14 right-0 bottom-0 z-30 flex w-full max-w-md flex-col border-l border-border bg-card shadow-2xl"
      >
        {isLoading && (
          <div className="flex flex-1 items-center justify-center text-sm text-muted-foreground">
            Loading profile...
          </div>
        )}

        {error && (
          <div className="p-5">
            <div className="flex items-center justify-between">
              <p className="text-sm text-destructive">{error.message}</p>
              <Button variant="ghost" size="sm" onClick={onClose}>
                <X className="h-4 w-4" />
              </Button>
            </div>
          </div>
        )}

        {detail && person && (
          <>
            {/* Header */}
            <div className="flex items-start justify-between gap-3 border-b border-border px-5 py-4">
              <div className="flex items-center gap-3 min-w-0">
                <div className="group relative shrink-0">
                  <PersonAvatar
                    key={person.avatar_url ?? person.id}
                    person={person}
                    size="lg"
                  />
                  <input
                    ref={avatarInputRef}
                    type="file"
                    accept="image/png,image/jpeg,image/webp,image/gif"
                    className="hidden"
                    onChange={(e) => {
                      const file = e.target.files?.[0];
                      if (file) {
                        uploadAvatar.mutate({ personId: person.id, file });
                      }
                      e.target.value = "";
                    }}
                  />
                  <button
                    type="button"
                    title="Upload photo"
                    disabled={uploadAvatar.isPending}
                    onClick={() => avatarInputRef.current?.click()}
                    className="absolute -right-1 -bottom-1 flex h-6 w-6 items-center justify-center rounded-full border border-border bg-card text-foreground shadow-xs hover:border-primary hover:text-primary cursor-pointer"
                  >
                    <Camera className="h-3 w-3" />
                  </button>
                </div>
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <h2 className="truncate text-base font-semibold text-foreground">
                      {getFullName(person)}
                    </h2>
                    {person.is_self && (
                      <span className="rounded-full bg-primary/15 px-2 py-0.5 text-[11px] font-medium text-primary">
                        You
                      </span>
                    )}
                  </div>
                  <p className="text-xs text-muted-foreground">
                    {[
                      formatLifespan(person),
                      person.location,
                      person.occupation,
                    ]
                      .filter(Boolean)
                      .join(" · ") || "No details yet"}
                  </p>
                  {person.avatar_url && (
                    <button
                      type="button"
                      onClick={() => deleteAvatar.mutate(person.id)}
                      className="mt-0.5 text-[11px] text-muted-foreground hover:text-destructive cursor-pointer"
                    >
                      Remove photo
                    </button>
                  )}
                  {uploadAvatar.error && (
                    <p className="mt-0.5 text-[11px] text-destructive">
                      {uploadAvatar.error.message}
                    </p>
                  )}
                </div>
              </div>

              <div className="flex items-center gap-1">
                {onFocusTree && (
                  <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    title="Focus family tree on this person"
                    onClick={() => onFocusTree(person.id)}
                  >
                    <Crosshair className="h-4 w-4" />
                  </Button>
                )}
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  onClick={onClose}
                  aria-label="Close inspector"
                >
                  <X className="h-4 w-4" />
                </Button>
              </div>
            </div>

            {/* Quick Add Row */}
            <div className="flex flex-wrap gap-1.5 border-b border-border bg-muted/40 px-5 py-2.5">
              {(
                ["parent", "partner", "child", "sibling"] as QuickFamilyRelation[]
              ).map((rel) => (
                <Button
                  key={rel}
                  type="button"
                  size="sm"
                  variant="outline"
                  className="h-7 gap-1 px-2 text-xs capitalize"
                  onClick={() => setQuickRelation(rel)}
                >
                  <Plus className="h-3 w-3" />
                  {rel}
                </Button>
              ))}
              <Button
                type="button"
                size="sm"
                variant="outline"
                className="h-7 gap-1 border-rose-200 px-2 text-xs text-rose-700 hover:bg-rose-50 hover:text-rose-800"
                onClick={() => setAddTieInitialType("dating")}
              >
                <Heart className="h-3 w-3" />
                Dating
              </Button>
              <Button
                type="button"
                size="sm"
                variant="outline"
                className="h-7 gap-1 px-2 text-xs"
                onClick={() => setAddTieInitialType("friend")}
              >
                <Plus className="h-3 w-3" />
                Friend
              </Button>
            </div>

            {/* Tabs */}
            <div className="flex border-b border-border px-5">
              <button
                type="button"
                onClick={() => setTab("overview")}
                className={`flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-sm font-medium transition-colors cursor-pointer ${
                  tab === "overview"
                    ? "border-primary text-foreground"
                    : "border-transparent text-muted-foreground hover:text-foreground"
                }`}
              >
                <User className="h-3.5 w-3.5" />
                Overview
              </button>
              <button
                type="button"
                onClick={() => setTab("connections")}
                className={`flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-sm font-medium transition-colors cursor-pointer ${
                  tab === "connections"
                    ? "border-primary text-foreground"
                    : "border-transparent text-muted-foreground hover:text-foreground"
                }`}
              >
                <Users className="h-3.5 w-3.5" />
                Connections ({totalConnections})
              </button>
              <button
                type="button"
                onClick={() => setTab("timeline")}
                className={`flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-sm font-medium transition-colors cursor-pointer ${
                  tab === "timeline"
                    ? "border-primary text-foreground"
                    : "border-transparent text-muted-foreground hover:text-foreground"
                }`}
              >
                <Calendar className="h-3.5 w-3.5" />
                Timeline
              </button>
            </div>

            {/* Tab Content */}
            <div className="flex-1 overflow-y-auto p-5">
              {tab === "overview" ? (
                <div className="space-y-5">
                  {/* Circles membership section */}
                  <div className="space-y-2 rounded-lg border border-border bg-muted/20 p-3">
                    <div className="flex items-center justify-between">
                      <span className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
                        <Tags className="h-3.5 w-3.5" />
                        Circles
                      </span>
                      {availableCircles.length > 0 && (
                        <select
                          aria-label="Add to circle"
                          value=""
                          onChange={(e) => {
                            if (!e.target.value) return;
                            addCircleMembers.mutate({
                              circleId: e.target.value,
                              payload: { person_ids: [person.id] },
                            });
                          }}
                          className="rounded border border-input bg-card px-2 py-0.5 text-xs text-foreground"
                        >
                          <option value="">+ Add circle...</option>
                          {availableCircles.map((c) => (
                            <option key={c.id} value={c.id}>
                              {c.name}
                            </option>
                          ))}
                        </select>
                      )}
                    </div>
                    {detail.circles.length === 0 ? (
                      <p className="text-xs text-muted-foreground">
                        Not in any circle yet.
                      </p>
                    ) : (
                      <div className="flex flex-wrap gap-1.5">
                        {detail.circles.map((c) => (
                          <span
                            key={c.id}
                            className="inline-flex items-center gap-1.5 rounded-full border border-border bg-card px-2.5 py-0.5 text-xs font-medium text-foreground"
                          >
                            <span
                              className="h-2 w-2 rounded-full"
                              style={{ backgroundColor: c.color }}
                            />
                            {c.name}
                            <button
                              type="button"
                              aria-label={`Remove from ${c.name}`}
                              onClick={() =>
                                removeCircleMember.mutate({
                                  circleId: c.id,
                                  personId: person.id,
                                })
                              }
                              className="ml-0.5 text-muted-foreground hover:text-destructive cursor-pointer"
                            >
                              <X className="h-3 w-3" />
                            </button>
                          </span>
                        ))}
                      </div>
                    )}
                  </div>

                  <form onSubmit={handleSave} className="space-y-4">
                    {updatePerson.error && (
                      <div
                        role="alert"
                        className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
                      >
                        {updatePerson.error.message}
                      </div>
                    )}
                    {savedBanner && (
                      <div className="rounded-md border border-primary/30 bg-accent px-3 py-2 text-xs font-medium text-accent-foreground">
                        Profile saved.
                      </div>
                    )}

                    <div className="grid grid-cols-2 gap-3">
                      <div className="space-y-1">
                        <Label htmlFor="pi-first">First name</Label>
                        <Input
                          id="pi-first"
                          required
                          value={firstName}
                          onChange={(e) => setFirstName(e.target.value)}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="pi-last">Last name</Label>
                        <Input
                          id="pi-last"
                          value={lastName}
                          onChange={(e) => setLastName(e.target.value)}
                        />
                      </div>
                    </div>

                    <div className="grid grid-cols-2 gap-3">
                      <div className="space-y-1">
                        <Label htmlFor="pi-nick">Nickname</Label>
                        <Input
                          id="pi-nick"
                          value={nickname}
                          onChange={(e) => setNickname(e.target.value)}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="pi-gender">Gender</Label>
                        <select
                          id="pi-gender"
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
                    </div>

                    <div className="grid grid-cols-3 gap-2">
                      <div className="col-span-2 space-y-1">
                        <Label htmlFor="pi-birth">Birth date</Label>
                        <Input
                          id="pi-birth"
                          type="date"
                          value={birthDate}
                          onChange={(e) => {
                            setBirthDate(e.target.value);
                            if (
                              e.target.value &&
                              birthPrecision === "unknown"
                            ) {
                              setBirthPrecision("exact");
                            }
                          }}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="pi-birth-prec">Precision</Label>
                        <select
                          id="pi-birth-prec"
                          value={birthPrecision}
                          disabled={!birthDate}
                          onChange={(e) =>
                            setBirthPrecision(e.target.value as DatePrecision)
                          }
                          className="flex h-10 w-full rounded-md border border-input bg-card px-2 py-2 text-sm disabled:opacity-50"
                        >
                          {DATE_PRECISIONS.map((opt) => (
                            <option key={opt.value} value={opt.value}>
                              {opt.label}
                            </option>
                          ))}
                        </select>
                      </div>
                    </div>

                    <div className="flex items-center gap-2">
                      <input
                        id="pi-living"
                        type="checkbox"
                        checked={isLiving}
                        onChange={(e) => {
                          setIsLiving(e.target.checked);
                          if (e.target.checked) {
                            setDeathDate("");
                            setDeathPrecision("unknown");
                          }
                        }}
                        className="h-4 w-4 rounded border-input accent-primary"
                      />
                      <Label htmlFor="pi-living">Living</Label>
                    </div>

                    {!isLiving && (
                      <div className="grid grid-cols-3 gap-2">
                        <div className="col-span-2 space-y-1">
                          <Label htmlFor="pi-death">Death date</Label>
                          <Input
                            id="pi-death"
                            type="date"
                            value={deathDate}
                            onChange={(e) => {
                              setDeathDate(e.target.value);
                              if (
                                e.target.value &&
                                deathPrecision === "unknown"
                              ) {
                                setDeathPrecision("exact");
                              }
                            }}
                          />
                        </div>
                        <div className="space-y-1">
                          <Label htmlFor="pi-death-prec">Precision</Label>
                          <select
                            id="pi-death-prec"
                            value={deathPrecision}
                            disabled={!deathDate}
                            onChange={(e) =>
                              setDeathPrecision(e.target.value as DatePrecision)
                            }
                            className="flex h-10 w-full rounded-md border border-input bg-card px-2 py-2 text-sm disabled:opacity-50"
                          >
                            {DATE_PRECISIONS.map((opt) => (
                              <option key={opt.value} value={opt.value}>
                                {opt.label}
                              </option>
                            ))}
                          </select>
                        </div>
                      </div>
                    )}

                    <div className="grid grid-cols-2 gap-3">
                      <div className="space-y-1">
                        <Label htmlFor="pi-location">Location</Label>
                        <Input
                          id="pi-location"
                          value={location}
                          onChange={(e) => setLocation(e.target.value)}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="pi-occupation">Occupation</Label>
                        <Input
                          id="pi-occupation"
                          value={occupation}
                          onChange={(e) => setOccupation(e.target.value)}
                        />
                      </div>
                    </div>

                    <div className="grid grid-cols-2 gap-3">
                      <div className="space-y-1">
                        <Label htmlFor="pi-email">Email</Label>
                        <Input
                          id="pi-email"
                          type="email"
                          value={email}
                          onChange={(e) => setEmail(e.target.value)}
                        />
                      </div>
                      <div className="space-y-1">
                        <Label htmlFor="pi-phone">Phone</Label>
                        <Input
                          id="pi-phone"
                          value={phone}
                          onChange={(e) => setPhone(e.target.value)}
                        />
                      </div>
                    </div>

                    <div className="space-y-1">
                      <Label htmlFor="pi-bio">Notes / Bio</Label>
                      <textarea
                        id="pi-bio"
                        rows={3}
                        value={bio}
                        onChange={(e) => setBio(e.target.value)}
                        className="flex w-full rounded-md border border-input bg-card px-3 py-2 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                      />
                    </div>

                    <div className="flex items-center justify-between pt-2">
                      {!person.is_self ? (
                        confirmDelete ? (
                          <div className="flex items-center gap-2">
                            <Button
                              type="button"
                              size="sm"
                              variant="destructive"
                              disabled={deletePerson.isPending}
                              onClick={handleDelete}
                            >
                              Confirm delete
                            </Button>
                            <Button
                              type="button"
                              size="sm"
                              variant="ghost"
                              onClick={() => setConfirmDelete(false)}
                            >
                              Cancel
                            </Button>
                          </div>
                        ) : (
                          <Button
                            type="button"
                            size="sm"
                            variant="ghost"
                            className="text-destructive hover:bg-destructive/10 hover:text-destructive"
                            onClick={() => setConfirmDelete(true)}
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                            Delete
                          </Button>
                        )
                      ) : (
                        <span className="text-xs text-muted-foreground">
                          Primary root profile
                        </span>
                      )}

                      <Button type="submit" disabled={updatePerson.isPending}>
                        {updatePerson.isPending ? "Saving..." : "Save changes"}
                      </Button>
                    </div>
                  </form>
                </div>
              ) : tab === "timeline" ? (
                <PersonTimelineTab
                  detail={detail}
                  onSelectPerson={onSelectPerson}
                />
              ) : (
                <div className="space-y-5">
                  <SocialGroup
                    title="Romantic"
                    emptyText="No dating / romantic ties yet."
                    accent="romantic"
                    ties={romanticTies}
                    onSelect={onSelectPerson}
                    onDelete={(id) => deleteRelationship.mutate(id)}
                  />

                  <SocialGroup
                    title="Social"
                    emptyText="No friend, colleague, or mentor ties yet."
                    accent="social"
                    ties={socialTies}
                    onSelect={onSelectPerson}
                    onDelete={(id) => deleteRelationship.mutate(id)}
                  />

                  <div className="border-t border-border pt-4 space-y-5">
                    <ConnectionGroup
                      title="Parents"
                      emptyText="No parents linked yet."
                      links={detail.parents}
                      onSelect={onSelectPerson}
                      onUnlink={(link) =>
                        removeUnionChild.mutate({
                          unionId: link.union_id,
                          childId: person.id,
                        })
                      }
                      unlinkTitle="Remove from this parent union"
                    />

                    <ConnectionGroup
                      title="Partners / Spouses"
                      emptyText="No family unions linked yet."
                      links={detail.partners}
                      showUnionType
                      onSelect={onSelectPerson}
                      onUnlink={(link) => deleteUnion.mutate(link.union_id)}
                      unlinkTitle="Delete union"
                    />

                    <ConnectionGroup
                      title="Children"
                      emptyText="No children linked yet."
                      links={detail.children}
                      onSelect={onSelectPerson}
                      onUnlink={(link) =>
                        removeUnionChild.mutate({
                          unionId: link.union_id,
                          childId: link.person.id,
                        })
                      }
                      unlinkTitle="Remove child from union"
                    />

                    <div className="space-y-2">
                      <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
                        Siblings ({detail.siblings.length})
                      </h3>
                      {detail.siblings.length === 0 ? (
                        <p className="text-xs text-muted-foreground">
                          No siblings linked yet.
                        </p>
                      ) : (
                        <div className="space-y-1.5">
                          {detail.siblings.map((sib: PersonSummary) => (
                            <button
                              key={sib.id}
                              type="button"
                              onClick={() => onSelectPerson(sib.id)}
                              className="flex w-full items-center justify-between rounded-lg border border-border px-3 py-2 text-left text-sm hover:bg-muted/60 cursor-pointer"
                            >
                              <span className="font-medium text-foreground">
                                {getFullName(sib)}
                              </span>
                              <span className="text-xs text-muted-foreground">
                                {formatLifespan(sib) ?? ""}
                              </span>
                            </button>
                          ))}
                        </div>
                      )}
                    </div>
                  </div>
                </div>
              )}
            </div>
          </>
        )}
      </aside>

      {person && quickRelation && (
        <QuickFamilyModal
          key={`${person.id}-${quickRelation}`}
          anchor={person}
          initialRelation={quickRelation}
          anchorUnions={detail?.unions ?? []}
          onClose={() => setQuickRelation(null)}
          onSuccess={(newPerson) => {
            onSelectPerson(newPerson.id);
          }}
        />
      )}

      {person && addTieInitialType && (
        <AddRelationshipModal
          key={`${person.id}-${addTieInitialType}`}
          open
          anchorPerson={person}
          initialRelationType={addTieInitialType}
          onClose={() => setAddTieInitialType(null)}
        />
      )}
    </>
  );
}

function SocialGroup({
  title,
  emptyText,
  accent,
  ties,
  onSelect,
  onDelete,
}: {
  title: string;
  emptyText: string;
  accent: "romantic" | "social";
  ties: SocialLinkSummary[];
  onSelect: (personId: string) => void;
  onDelete: (relationshipId: string) => void;
}) {
  return (
    <div className="space-y-2">
      <h3 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
        {accent === "romantic" && (
          <Heart className="h-3 w-3 text-rose-500 fill-rose-500" />
        )}
        {title} ({ties.length})
      </h3>
      {ties.length === 0 ? (
        <p className="text-xs text-muted-foreground">{emptyText}</p>
      ) : (
        <div className="space-y-1.5">
          {ties.map((tie) => {
            const label = formatSocialRelationLabel(tie.relation_type, {
              targetGender: tie.person.gender,
              direction: tie.direction,
              customLabel: tie.custom_label,
            });
            return (
              <div
                key={tie.id}
                className={`flex items-center justify-between gap-2 rounded-lg border px-3 py-2 ${
                  accent === "romantic"
                    ? "border-rose-200/80 bg-rose-50/40"
                    : "border-border"
                }`}
              >
                <button
                  type="button"
                  onClick={() => onSelect(tie.person.id)}
                  className="min-w-0 flex-1 text-left cursor-pointer"
                >
                  <div className="flex items-center gap-2">
                    <span className="truncate text-sm font-medium text-foreground hover:underline">
                      {getFullName(tie.person)}
                    </span>
                    <span
                      className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                        accent === "romantic"
                          ? "bg-rose-100 text-rose-800"
                          : "bg-indigo-100/80 text-indigo-800"
                      }`}
                    >
                      {label}
                    </span>
                  </div>
                  {(tie.how_we_met || tie.closeness) && (
                    <div className="mt-0.5 truncate text-xs text-muted-foreground">
                      {[
                        tie.closeness ? `Closeness ${tie.closeness}/5` : null,
                        tie.how_we_met,
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                    </div>
                  )}
                </button>
                <button
                  type="button"
                  title="Remove tie"
                  onClick={() => onDelete(tie.id)}
                  className="rounded p-1 text-muted-foreground hover:bg-destructive/10 hover:text-destructive cursor-pointer"
                >
                  <Unlink className="h-3.5 w-3.5" />
                </button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

function ConnectionGroup({
  title,
  emptyText,
  links,
  showUnionType = false,
  onSelect,
  onUnlink,
  unlinkTitle,
}: {
  title: string;
  emptyText: string;
  links: FamilyLinkSummary[];
  showUnionType?: boolean;
  onSelect: (personId: string) => void;
  onUnlink: (link: FamilyLinkSummary) => void;
  unlinkTitle: string;
}) {
  return (
    <div className="space-y-2">
      <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
        {title} ({links.length})
      </h3>
      {links.length === 0 ? (
        <p className="text-xs text-muted-foreground">{emptyText}</p>
      ) : (
        <div className="space-y-1.5">
          {links.map((link) => {
            const badge = showUnionType
              ? formatUnionType(link.union_type)
              : link.relationship_kind && link.relationship_kind !== "biological"
                ? formatRelationshipKind(link.relationship_kind)
                : null;
            return (
              <div
                key={`${link.union_id}-${link.person.id}`}
                className="flex items-center justify-between gap-2 rounded-lg border border-border px-3 py-2"
              >
                <button
                  type="button"
                  onClick={() => onSelect(link.person.id)}
                  className="min-w-0 flex-1 text-left cursor-pointer"
                >
                  <div className="flex items-center gap-2">
                    <span className="truncate text-sm font-medium text-foreground hover:underline">
                      {getFullName(link.person)}
                    </span>
                    {badge && (
                      <span className="rounded bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground">
                        {badge}
                      </span>
                    )}
                  </div>
                  <div className="text-xs text-muted-foreground">
                    {formatLifespan(link.person) ?? ""}
                  </div>
                </button>
                <button
                  type="button"
                  onClick={() => onUnlink(link)}
                  title={unlinkTitle}
                  className="rounded p-1 text-muted-foreground hover:bg-destructive/10 hover:text-destructive cursor-pointer"
                >
                  <Unlink className="h-3.5 w-3.5" />
                </button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
