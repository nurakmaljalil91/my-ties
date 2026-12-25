import {
  Calendar,
  MapPin,
  Plus,
  Sparkles,
  Trash2,
} from "lucide-react";
import { useMemo, useState, type FormEvent } from "react";
import type { PersonDetailResponse } from "@/api/client";
import { usePeopleList } from "@/api/people";
import {
  useCreateLifeEvent,
  useDeleteLifeEvent,
  useLifeEvents,
} from "@/api/phase3";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  formatDateWithPrecision,
  formatUnionType,
  getFullName,
} from "@/lib/person";

interface PersonTimelineTabProps {
  detail: PersonDetailResponse;
  onSelectPerson: (personId: string) => void;
}

const EVENT_TYPES = [
  { value: "milestone", label: "Milestone" },
  { value: "wedding", label: "Wedding" },
  { value: "graduation", label: "Graduation" },
  { value: "trip", label: "Trip" },
  { value: "reunion", label: "Reunion" },
  { value: "career", label: "Career" },
  { value: "home", label: "Moved / Home" },
  { value: "other", label: "Other" },
] as const;

interface SyntheticMilestone {
  id: string;
  sortDate: string;
  dateLabel: string;
  title: string;
  badge: string;
  kind: "birth" | "union" | "death";
}

export function PersonTimelineTab({
  detail,
  onSelectPerson,
}: PersonTimelineTabProps) {
  const { person } = detail;
  const { data: events = [], isLoading } = useLifeEvents(person.id);
  const createEvent = useCreateLifeEvent();
  const deleteEvent = useDeleteLifeEvent();

  const [showForm, setShowForm] = useState(false);
  const [title, setTitle] = useState("");
  const [eventType, setEventType] = useState("milestone");
  const [eventDate, setEventDate] = useState("");
  const [location, setLocation] = useState("");
  const [notes, setNotes] = useState("");
  const [extraParticipantIds, setExtraParticipantIds] = useState<string[]>([]);

  const { data: peopleData } = usePeopleList({ limit: 100 }, showForm);
  const otherPeople = (peopleData?.items ?? []).filter(
    (p) => p.id !== person.id,
  );

  const syntheticMilestones = useMemo<SyntheticMilestone[]>(() => {
    const items: SyntheticMilestone[] = [];
    if (person.birth_date) {
      items.push({
        id: "milestone-birth",
        sortDate: person.birth_date,
        dateLabel:
          formatDateWithPrecision(
            person.birth_date,
            person.birth_date_precision,
          ) ?? person.birth_date,
        title: `Born`,
        badge: "Birth",
        kind: "birth",
      });
    }
    for (const u of detail.unions) {
      if (u.start_date) {
        const partner = detail.partners.find((p) => p.union_id === u.id);
        items.push({
          id: `milestone-union-${u.id}`,
          sortDate: u.start_date,
          dateLabel: formatDateWithPrecision(u.start_date, "exact") ?? u.start_date,
          title: partner
            ? `${formatUnionType(u.union_type)} with ${getFullName(partner.person)}`
            : formatUnionType(u.union_type),
          badge: "Family",
          kind: "union",
        });
      }
    }
    if (person.death_date) {
      items.push({
        id: "milestone-death",
        sortDate: person.death_date,
        dateLabel:
          formatDateWithPrecision(
            person.death_date,
            person.death_date_precision,
          ) ?? person.death_date,
        title: "Passed away",
        badge: "Memorial",
        kind: "death",
      });
    }
    return items.sort((a, b) => b.sortDate.localeCompare(a.sortDate));
  }, [detail.partners, detail.unions, person]);

  function toggleExtraParticipant(pid: string) {
    setExtraParticipantIds((prev) =>
      prev.includes(pid) ? prev.filter((id) => id !== pid) : [...prev, pid],
    );
  }

  function handleCreate(e: FormEvent) {
    e.preventDefault();
    createEvent.mutate(
      {
        title,
        event_type: eventType,
        event_date: eventDate || null,
        location: location || null,
        notes: notes || null,
        participants: [
          { person_id: person.id, role: null },
          ...extraParticipantIds.map((pid) => ({ person_id: pid, role: null })),
        ],
      },
      {
        onSuccess: () => {
          setTitle("");
          setEventType("milestone");
          setEventDate("");
          setLocation("");
          setNotes("");
          setExtraParticipantIds([]);
          setShowForm(false);
        },
      },
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <p className="text-xs text-muted-foreground">
          Life events, shared memories, and milestones.
        </p>
        <Button
          type="button"
          size="sm"
          variant={showForm ? "secondary" : "outline"}
          onClick={() => setShowForm((v) => !v)}
        >
          <Plus className="h-3.5 w-3.5" />
          Add event
        </Button>
      </div>

      {showForm && (
        <form
          onSubmit={handleCreate}
          className="space-y-3 rounded-lg border border-border bg-muted/30 p-3.5"
        >
          {createEvent.error && (
            <p className="text-xs text-destructive">
              {createEvent.error.message}
            </p>
          )}
          <div className="space-y-1">
            <Label htmlFor="ev-title">Title *</Label>
            <Input
              id="ev-title"
              required
              placeholder="e.g., Family Reunion in Penang, Graduation"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
            />
          </div>

          <div className="grid grid-cols-2 gap-2.5">
            <div className="space-y-1">
              <Label htmlFor="ev-type">Type</Label>
              <select
                id="ev-type"
                value={eventType}
                onChange={(e) => setEventType(e.target.value)}
                className="flex h-10 w-full rounded-md border border-input bg-card px-2.5 text-sm"
              >
                {EVENT_TYPES.map((t) => (
                  <option key={t.value} value={t.value}>
                    {t.label}
                  </option>
                ))}
              </select>
            </div>
            <div className="space-y-1">
              <Label htmlFor="ev-date">Date</Label>
              <Input
                id="ev-date"
                type="date"
                value={eventDate}
                onChange={(e) => setEventDate(e.target.value)}
              />
            </div>
          </div>

          <div className="space-y-1">
            <Label htmlFor="ev-location">Location</Label>
            <Input
              id="ev-location"
              placeholder="City or venue"
              value={location}
              onChange={(e) => setLocation(e.target.value)}
            />
          </div>

          {otherPeople.length > 0 && (
            <div className="space-y-1">
              <Label>Also with (optional)</Label>
              <div className="flex max-h-24 flex-wrap gap-1 overflow-y-auto rounded-md border border-input bg-card p-2">
                {otherPeople.map((p) => {
                  const active = extraParticipantIds.includes(p.id);
                  return (
                    <button
                      key={p.id}
                      type="button"
                      onClick={() => toggleExtraParticipant(p.id)}
                      className={`rounded-full border px-2 py-0.5 text-[11px] transition-colors cursor-pointer ${
                        active
                          ? "border-primary bg-accent font-medium text-accent-foreground"
                          : "border-border text-muted-foreground hover:text-foreground"
                      }`}
                    >
                      {getFullName(p)}
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          <div className="space-y-1">
            <Label htmlFor="ev-notes">Notes</Label>
            <textarea
              id="ev-notes"
              rows={2}
              value={notes}
              onChange={(e) => setNotes(e.target.value)}
              className="flex w-full rounded-md border border-input bg-card px-3 py-2 text-sm"
            />
          </div>

          <div className="flex justify-end gap-2">
            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => setShowForm(false)}
            >
              Cancel
            </Button>
            <Button type="submit" size="sm" disabled={createEvent.isPending}>
              {createEvent.isPending ? "Saving..." : "Save event"}
            </Button>
          </div>
        </form>
      )}

      {/* Life Events */}
      <div className="space-y-2.5">
        <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
          Shared Events ({events.length})
        </h3>
        {isLoading ? (
          <p className="text-xs text-muted-foreground">Loading timeline...</p>
        ) : events.length === 0 ? (
          <p className="rounded-lg border border-dashed border-border p-3 text-xs text-muted-foreground">
            No life events recorded yet. Click &ldquo;Add event&rdquo; to log
            trips, weddings, reunions, or milestones.
          </p>
        ) : (
          <div className="space-y-2 border-l-2 border-border pl-3.5">
            {events.map((ev) => (
              <div
                key={ev.id}
                className="relative rounded-lg border border-border bg-card p-3 shadow-2xs"
              >
                <span className="absolute top-4 -left-[21px] h-2.5 w-2.5 rounded-full border-2 border-card bg-primary" />
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="flex items-center gap-1.5">
                      <span className="text-sm font-medium text-foreground">
                        {ev.title}
                      </span>
                      <span className="rounded bg-muted px-1.5 py-0.5 text-[10px] capitalize text-muted-foreground">
                        {ev.event_type}
                      </span>
                    </div>
                    <div className="mt-1 flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
                      {ev.event_date && (
                        <span className="inline-flex items-center gap-1">
                          <Calendar className="h-3 w-3" />
                          {formatDateWithPrecision(ev.event_date, "exact")}
                        </span>
                      )}
                      {ev.location && (
                        <span className="inline-flex items-center gap-1">
                          <MapPin className="h-3 w-3" />
                          {ev.location}
                        </span>
                      )}
                    </div>
                  </div>
                  <button
                    type="button"
                    title="Delete event"
                    onClick={() => deleteEvent.mutate(ev.id)}
                    className="rounded p-1 text-muted-foreground hover:bg-destructive/10 hover:text-destructive cursor-pointer"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>

                {ev.notes && (
                  <p className="mt-1.5 text-xs text-muted-foreground">
                    {ev.notes}
                  </p>
                )}

                {ev.participants.length > 1 && (
                  <div className="mt-2 flex flex-wrap gap-1">
                    {ev.participants
                      .filter((part) => part.person.id !== person.id)
                      .map((part) => (
                        <button
                          key={part.person.id}
                          type="button"
                          onClick={() => onSelectPerson(part.person.id)}
                          className="rounded-full bg-muted px-2 py-0.5 text-[11px] font-medium text-foreground hover:bg-accent hover:text-accent-foreground cursor-pointer"
                        >
                          {getFullName(part.person)}
                        </button>
                      ))}
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Synthetic Profile Milestones */}
      {syntheticMilestones.length > 0 && (
        <div className="space-y-2 border-t border-border pt-4">
          <h3 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
            <Sparkles className="h-3 w-3" />
            Profile Dates
          </h3>
          <div className="space-y-1.5 border-l-2 border-border/70 pl-3.5">
            {syntheticMilestones.map((m) => (
              <div
                key={m.id}
                className="flex items-center justify-between rounded-md bg-muted/30 px-3 py-2 text-xs"
              >
                <div>
                  <span className="font-medium text-foreground">{m.title}</span>
                  <span className="ml-2 text-muted-foreground">
                    {m.dateLabel}
                  </span>
                </div>
                <span className="rounded bg-card px-1.5 py-0.5 text-[10px] text-muted-foreground">
                  {m.badge}
                </span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
