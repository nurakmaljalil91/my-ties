import type { components } from "./schema";

export type ErrorResponse = components["schemas"]["ErrorResponse"];
export type AuthUserResponse = components["schemas"]["AuthUserResponse"];
export type RegisterRequest = components["schemas"]["RegisterRequest"];
export type LoginRequest = components["schemas"]["LoginRequest"];
export type HealthResponse = components["schemas"]["HealthResponse"];

export type DatePrecision = components["schemas"]["DatePrecision"];
export type ContactInfo = components["schemas"]["ContactInfo"];
export type Person = components["schemas"]["Person"];
export type PersonSummary = components["schemas"]["PersonSummary"];
export type FamilyLinkSummary = components["schemas"]["FamilyLinkSummary"];
export type RelationshipDirection =
  components["schemas"]["RelationshipDirection"];
export type SocialLinkSummary = components["schemas"]["SocialLinkSummary"];
export type CreatePersonRequest = components["schemas"]["CreatePersonRequest"];
export type UpdatePersonRequest = components["schemas"]["UpdatePersonRequest"];
export type PaginatedPeopleResponse =
  components["schemas"]["PaginatedPeopleResponse"];
export type PersonDetailResponse =
  components["schemas"]["PersonDetailResponse"];
export type QuickFamilyRelation = components["schemas"]["QuickFamilyRelation"];
export type QuickFamilyRequest = components["schemas"]["QuickFamilyRequest"];
export type QuickFamilyResponse = components["schemas"]["QuickFamilyResponse"];

export type UnionType = components["schemas"]["UnionType"];
export type ChildRelationshipKind =
  components["schemas"]["ChildRelationshipKind"];
export type UnionRecord = components["schemas"]["UnionRecord"];
export type UnionChildRecord = components["schemas"]["UnionChildRecord"];
export type CreateUnionRequest = components["schemas"]["CreateUnionRequest"];
export type UpdateUnionRequest = components["schemas"]["UpdateUnionRequest"];
export type AddUnionChildRequest =
  components["schemas"]["AddUnionChildRequest"];
export type UpdateUnionChildRequest =
  components["schemas"]["UpdateUnionChildRequest"];

export type SocialRelationType = components["schemas"]["SocialRelationType"];
export type RelationshipRecord = components["schemas"]["RelationshipRecord"];
export type CreateRelationshipRequest =
  components["schemas"]["CreateRelationshipRequest"];
export type UpdateRelationshipRequest =
  components["schemas"]["UpdateRelationshipRequest"];

export type CircleWithCount = components["schemas"]["CircleWithCount"];
export type CircleMembershipSummary =
  components["schemas"]["CircleMembershipSummary"];
export type PersonCircleLink = components["schemas"]["PersonCircleLink"];
export type CreateCircleRequest = components["schemas"]["CreateCircleRequest"];
export type UpdateCircleRequest = components["schemas"]["UpdateCircleRequest"];
export type AddCircleMembersRequest =
  components["schemas"]["AddCircleMembersRequest"];

export type LifeEventRecord = components["schemas"]["LifeEventRecord"];
export type LifeEventParticipantInput =
  components["schemas"]["LifeEventParticipantInput"];
export type LifeEventParticipantSummary =
  components["schemas"]["LifeEventParticipantSummary"];
export type LifeEventWithParticipants =
  components["schemas"]["LifeEventWithParticipants"];
export type CreateLifeEventRequest =
  components["schemas"]["CreateLifeEventRequest"];
export type UpdateLifeEventRequest =
  components["schemas"]["UpdateLifeEventRequest"];

export type FamilyGraphResponse = components["schemas"]["FamilyGraphResponse"];
export type NetworkEdgeCategory = components["schemas"]["NetworkEdgeCategory"];
export type NetworkNode = components["schemas"]["NetworkNode"];
export type NetworkEdge = components["schemas"]["NetworkEdge"];
export type NetworkGraphResponse =
  components["schemas"]["NetworkGraphResponse"];
export type PathScope = components["schemas"]["PathScope"];
export type PathEdge = components["schemas"]["PathEdge"];
export type PathStep = components["schemas"]["PathStep"];
export type ShortestPathResponse =
  components["schemas"]["ShortestPathResponse"];
export type GraphStatsResponse = components["schemas"]["GraphStatsResponse"];

export type ExportBundle = components["schemas"]["ExportBundle"];
export type ImportGedcomRequest = components["schemas"]["ImportGedcomRequest"];
export type ImportSummary = components["schemas"]["ImportSummary"];

export type ShareScope = components["schemas"]["ShareScope"];
export type ContributionStatus = components["schemas"]["ContributionStatus"];
export type ShareLinkWithCounts = components["schemas"]["ShareLinkWithCounts"];
export type CreateShareLinkRequest =
  components["schemas"]["CreateShareLinkRequest"];
export type PublicPerson = components["schemas"]["PublicPerson"];
export type PublicUnion = components["schemas"]["PublicUnion"];
export type PublicUnionChild = components["schemas"]["PublicUnionChild"];
export type PublicNetworkEdge = components["schemas"]["PublicNetworkEdge"];
export type PublicShareResponse = components["schemas"]["PublicShareResponse"];
export type ShareContributionRecord =
  components["schemas"]["ShareContributionRecord"];
export type SubmitContributionRequest =
  components["schemas"]["SubmitContributionRequest"];

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details?: unknown;

  constructor(status: number, code: string, message: string, details?: unknown) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = code;
    this.details = details;
  }
}

export async function apiRequest<T>(
  path: string,
  init: RequestInit = {},
): Promise<T> {
  const headers = new Headers(init.headers);
  if (
    init.body &&
    !(init.body instanceof FormData) &&
    !headers.has("Content-Type")
  ) {
    headers.set("Content-Type", "application/json");
  }

  const response = await fetch(path, {
    ...init,
    headers,
    credentials: "include",
  });

  if (response.status === 204) {
    return undefined as T;
  }

  const isJson = response.headers
    .get("content-type")
    ?.includes("application/json");
  const body = isJson ? await response.json() : null;

  if (!response.ok) {
    const errBody = (body as ErrorResponse | null)?.error;
    throw new ApiError(
      response.status,
      errBody?.code ?? "HTTP_ERROR",
      errBody?.message ?? response.statusText,
      errBody?.details,
    );
  }

  return body as T;
}
