import type {
  ChildRelationshipKind,
  DatePrecision,
  Person,
  PersonSummary,
  UnionType,
} from "@/api/client";

type PersonLike = Pick<
  Person | PersonSummary,
  | "first_name"
  | "last_name"
  | "nickname"
  | "birth_date"
  | "birth_date_precision"
  | "death_date"
  | "death_date_precision"
  | "is_living"
>;

export function getFullName(
  person: Pick<PersonLike, "first_name" | "last_name">,
): string {
  return [person.first_name, person.last_name].filter(Boolean).join(" ");
}

export function getInitials(
  person: Pick<PersonLike, "first_name" | "last_name">,
): string {
  const first = person.first_name.trim().charAt(0).toUpperCase();
  const last = person.last_name?.trim().charAt(0).toUpperCase() ?? "";
  return `${first}${last}` || "?";
}

function parseIsoYear(isoDate: string): string {
  return isoDate.slice(0, 4);
}

export function formatYearWithPrecision(
  date: string | null | undefined,
  precision: DatePrecision,
): string | null {
  if (!date) return null;
  const year = parseIsoYear(date);
  if (precision === "approximate") {
    return `c. ${year}`;
  }
  return year;
}

export function formatDateWithPrecision(
  date: string | null | undefined,
  precision: DatePrecision,
): string | null {
  if (!date) return null;
  const [y, m, d] = date.split("-").map(Number);
  if (!y) return null;
  const utcDate = new Date(Date.UTC(y, (m || 1) - 1, d || 1));

  switch (precision) {
    case "year":
      return String(y);
    case "approximate":
      return `c. ${y}`;
    case "month":
      return utcDate.toLocaleDateString("en-US", {
        month: "short",
        year: "numeric",
        timeZone: "UTC",
      });
    case "exact":
    case "unknown":
    default:
      return utcDate.toLocaleDateString("en-US", {
        month: "short",
        day: "numeric",
        year: "numeric",
        timeZone: "UTC",
      });
  }
}

export function formatLifespan(person: PersonLike): string | null {
  const birth = formatYearWithPrecision(
    person.birth_date,
    person.birth_date_precision,
  );
  const death = formatYearWithPrecision(
    person.death_date,
    person.death_date_precision,
  );

  if (birth && death) {
    return `${birth} – ${death}`;
  }
  if (birth && !person.is_living) {
    return `${birth} – ?`;
  }
  if (birth) {
    return `b. ${birth}`;
  }
  if (death) {
    return `d. ${death}`;
  }
  if (!person.is_living) {
    return "Deceased";
  }
  return null;
}

export function formatUnionType(unionType: UnionType): string {
  const labels: Record<UnionType, string> = {
    marriage: "Married",
    engaged: "Engaged",
    partnership: "Partners",
    divorced: "Divorced",
    separated: "Separated",
    widowed: "Widowed",
    single_parent: "Single parent",
    other: "Union",
  };
  return labels[unionType];
}

export function formatRelationshipKind(kind: ChildRelationshipKind): string {
  const labels: Record<ChildRelationshipKind, string> = {
    biological: "Biological",
    adopted: "Adopted",
    step: "Step",
    foster: "Foster",
    guardian: "Guardian",
  };
  return labels[kind];
}
