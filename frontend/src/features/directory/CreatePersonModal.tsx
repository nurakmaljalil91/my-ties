import { X } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { DatePrecision, Person } from "@/api/client";
import { useCreatePerson } from "@/api/people";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

interface CreatePersonModalProps {
  open: boolean;
  onClose: () => void;
  onCreated?: (person: Person) => void;
}

const DATE_PRECISIONS: Array<{ value: DatePrecision; label: string }> = [
  { value: "exact", label: "Exact" },
  { value: "month", label: "Month" },
  { value: "year", label: "Year" },
  { value: "approximate", label: "Approx." },
  { value: "unknown", label: "Unknown" },
];

export function CreatePersonModal({
  open,
  onClose,
  onCreated,
}: CreatePersonModalProps) {
  const createPerson = useCreatePerson();
  const [firstName, setFirstName] = useState("");
  const [lastName, setLastName] = useState("");
  const [nickname, setNickname] = useState("");
  const [gender, setGender] = useState("");
  const [isLiving, setIsLiving] = useState(true);
  const [birthDate, setBirthDate] = useState("");
  const [birthPrecision, setBirthPrecision] = useState<DatePrecision>("exact");
  const [deathDate, setDeathDate] = useState("");
  const [deathPrecision, setDeathPrecision] = useState<DatePrecision>("exact");
  const [location, setLocation] = useState("");
  const [occupation, setOccupation] = useState("");
  const [bio, setBio] = useState("");

  if (!open) return null;

  function resetAndClose() {
    setFirstName("");
    setLastName("");
    setNickname("");
    setGender("");
    setIsLiving(true);
    setBirthDate("");
    setBirthPrecision("exact");
    setDeathDate("");
    setDeathPrecision("exact");
    setLocation("");
    setOccupation("");
    setBio("");
    createPerson.reset();
    onClose();
  }

  function handleSubmit(e: FormEvent) {
    e.preventDefault();
    createPerson.mutate(
      {
        first_name: firstName,
        last_name: lastName || null,
        nickname: nickname || null,
        gender: gender || null,
        is_living: isLiving,
        birth_date: birthDate || null,
        birth_date_precision: birthDate ? birthPrecision : "unknown",
        death_date: !isLiving && deathDate ? deathDate : null,
        death_date_precision:
          !isLiving && deathDate ? deathPrecision : "unknown",
        location: location || null,
        occupation: occupation || null,
        bio: bio || null,
      },
      {
        onSuccess: (person) => {
          onCreated?.(person);
          resetAndClose();
        },
      },
    );
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="create-person-title"
    >
      <div className="max-h-[90vh] w-full max-w-lg overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <h2
            id="create-person-title"
            className="text-base font-semibold text-foreground"
          >
            Add Person
          </h2>
          <button
            type="button"
            onClick={resetAndClose}
            className="rounded-md p-1 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer"
            aria-label="Close"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="space-y-4 p-5">
          {createPerson.error && (
            <div
              role="alert"
              className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
            >
              {createPerson.error.message}
            </div>
          )}

          <div className="grid grid-cols-2 gap-3">
            <div className="space-y-1.5">
              <Label htmlFor="cp-first">First name *</Label>
              <Input
                id="cp-first"
                required
                autoFocus
                placeholder="Amina"
                value={firstName}
                onChange={(e) => setFirstName(e.target.value)}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="cp-last">Last name</Label>
              <Input
                id="cp-last"
                placeholder="Rahman"
                value={lastName}
                onChange={(e) => setLastName(e.target.value)}
              />
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div className="space-y-1.5">
              <Label htmlFor="cp-nick">Nickname</Label>
              <Input
                id="cp-nick"
                placeholder="Mina"
                value={nickname}
                onChange={(e) => setNickname(e.target.value)}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="cp-gender">Gender</Label>
              <select
                id="cp-gender"
                value={gender}
                onChange={(e) => setGender(e.target.value)}
                className="flex h-10 w-full rounded-md border border-input bg-card px-3 py-2 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              >
                <option value="">Unspecified</option>
                <option value="female">Female</option>
                <option value="male">Male</option>
                <option value="non_binary">Non-binary</option>
                <option value="other">Other</option>
              </select>
            </div>
          </div>

          <div className="grid grid-cols-3 gap-3">
            <div className="col-span-2 space-y-1.5">
              <Label htmlFor="cp-birth">Birth date</Label>
              <Input
                id="cp-birth"
                type="date"
                value={birthDate}
                onChange={(e) => setBirthDate(e.target.value)}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="cp-birth-prec">Precision</Label>
              <select
                id="cp-birth-prec"
                value={birthPrecision}
                onChange={(e) =>
                  setBirthPrecision(e.target.value as DatePrecision)
                }
                disabled={!birthDate}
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

          <div className="flex items-center gap-2 pt-1">
            <input
              id="cp-living"
              type="checkbox"
              checked={isLiving}
              onChange={(e) => {
                setIsLiving(e.target.checked);
                if (e.target.checked) setDeathDate("");
              }}
              className="h-4 w-4 rounded border-input accent-primary"
            />
            <Label htmlFor="cp-living">Living</Label>
          </div>

          {!isLiving && (
            <div className="grid grid-cols-3 gap-3">
              <div className="col-span-2 space-y-1.5">
                <Label htmlFor="cp-death">Death date</Label>
                <Input
                  id="cp-death"
                  type="date"
                  value={deathDate}
                  onChange={(e) => setDeathDate(e.target.value)}
                />
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="cp-death-prec">Precision</Label>
                <select
                  id="cp-death-prec"
                  value={deathPrecision}
                  onChange={(e) =>
                    setDeathPrecision(e.target.value as DatePrecision)
                  }
                  disabled={!deathDate}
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
            <div className="space-y-1.5">
              <Label htmlFor="cp-location">Location</Label>
              <Input
                id="cp-location"
                placeholder="Kuala Lumpur"
                value={location}
                onChange={(e) => setLocation(e.target.value)}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="cp-occupation">Occupation</Label>
              <Input
                id="cp-occupation"
                placeholder="Architect"
                value={occupation}
                onChange={(e) => setOccupation(e.target.value)}
              />
            </div>
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="cp-bio">Notes / Bio</Label>
            <textarea
              id="cp-bio"
              rows={2}
              value={bio}
              onChange={(e) => setBio(e.target.value)}
              placeholder="Short background or how you know them..."
              className="flex w-full rounded-md border border-input bg-card px-3 py-2 text-sm placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            />
          </div>

          <div className="flex justify-end gap-2 pt-2">
            <Button type="button" variant="outline" onClick={resetAndClose}>
              Cancel
            </Button>
            <Button type="submit" disabled={createPerson.isPending}>
              {createPerson.isPending ? "Saving..." : "Add person"}
            </Button>
          </div>
        </form>
      </div>
    </div>
  );
}
