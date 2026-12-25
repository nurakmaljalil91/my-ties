import type {
  PathEdge,
  RelationshipDirection,
  SocialRelationType,
} from "@/api/client";

export const CIRCLE_COLOR_PRESETS = [
  "#6366f1", // indigo
  "#0f766e", // teal
  "#ec4899", // pink
  "#f59e0b", // amber
  "#3b82f6", // blue
  "#8b5cf6", // violet
  "#10b981", // emerald
  "#ef4444", // red
] as const;

export const SOCIAL_RELATION_OPTIONS: Array<{
  value: SocialRelationType;
  label: string;
  group: "Romantic" | "Social";
}> = [
  { value: "dating", label: "Boyfriend / Girlfriend (Dating)", group: "Romantic" },
  {
    value: "ex_partner",
    label: "Ex-Boyfriend / Ex-Girlfriend",
    group: "Romantic",
  },
  { value: "friend", label: "Friend", group: "Social" },
  { value: "close_friend", label: "Close Friend", group: "Social" },
  { value: "best_friend", label: "Best Friend", group: "Social" },
  { value: "colleague", label: "Colleague", group: "Social" },
  { value: "classmate", label: "Classmate", group: "Social" },
  { value: "mentor", label: "Mentor", group: "Social" },
  { value: "neighbor", label: "Neighbor", group: "Social" },
  { value: "acquaintance", label: "Acquaintance", group: "Social" },
  { value: "introduced_by", label: "Introduced by", group: "Social" },
  { value: "custom", label: "Custom...", group: "Social" },
];

export function isRomanticRelation(type: SocialRelationType): boolean {
  return type === "dating" || type === "ex_partner";
}

/**
 * Formats a social or romantic tie label contextually using the target person's
 * gender (e.g., `dating` -> Boyfriend / Girlfriend / Partner) and edge direction.
 */
export function formatSocialRelationLabel(
  type: SocialRelationType,
  options?: {
    targetGender?: string | null;
    direction?: RelationshipDirection;
    customLabel?: string | null;
  },
): string {
  const gender = options?.targetGender?.toLowerCase();
  const direction = options?.direction ?? "undirected";

  if (type === "dating") {
    if (gender === "female") return "Girlfriend";
    if (gender === "male") return "Boyfriend";
    return "Partner";
  }

  if (type === "ex_partner") {
    if (gender === "female") return "Ex-Girlfriend";
    if (gender === "male") return "Ex-Boyfriend";
    return "Ex-Partner";
  }

  if (type === "mentor") {
    if (direction === "outgoing") return "Mentee";
    if (direction === "incoming") return "Mentor";
    return "Mentor";
  }

  if (type === "introduced_by") {
    if (direction === "outgoing") return "Introduced by";
    if (direction === "incoming") return "Introduced";
    return "Introduced by";
  }

  if (type === "custom" && options?.customLabel) {
    return options.customLabel;
  }

  const labels: Record<SocialRelationType, string> = {
    dating: "Partner",
    ex_partner: "Ex-Partner",
    friend: "Friend",
    close_friend: "Close Friend",
    best_friend: "Best Friend",
    colleague: "Colleague",
    classmate: "Classmate",
    mentor: "Mentor",
    neighbor: "Neighbor",
    acquaintance: "Acquaintance",
    introduced_by: "Introduced by",
    custom: "Custom",
  };
  return labels[type];
}

export function formatPathEdgeLabel(
  edge: PathEdge,
  targetGender?: string | null,
): string {
  if (edge.relation_type === "dating" || edge.relation_type === "ex_partner") {
    return formatSocialRelationLabel(edge.relation_type, { targetGender });
  }
  if (edge.relation_type === "parent_of") return "parent of";
  if (edge.relation_type === "child_of") return "child of";
  return edge.label.replace(/_/g, " ");
}
