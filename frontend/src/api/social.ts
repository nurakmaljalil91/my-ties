import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ApiError,
  apiRequest,
  type AddCircleMembersRequest,
  type CircleWithCount,
  type CreateCircleRequest,
  type CreateRelationshipRequest,
  type GraphStatsResponse,
  type NetworkGraphResponse,
  type PathScope,
  type PersonCircleLink,
  type RelationshipRecord,
  type ShortestPathResponse,
  type SocialRelationType,
  type UpdateCircleRequest,
  type UpdateRelationshipRequest,
} from "./client";
import { graphKeys, peopleKeys } from "./people";

export interface NetworkGraphParams {
  circleIds?: string[];
  includeFamily?: boolean;
  minCloseness?: number;
}

export interface ShortestPathParams {
  from?: string;
  to?: string;
  scope?: PathScope;
  maxDepth?: number;
}

export const socialKeys = {
  all: ["social"] as const,
  relationships: (personId?: string) =>
    ["social", "relationships", personId ?? "all"] as const,
  circles: ["social", "circles"] as const,
  network: (params: NetworkGraphParams) =>
    ["graph", "network", params] as const,
  path: (params: ShortestPathParams) => ["graph", "path", params] as const,
  stats: ["graph", "stats"] as const,
};

function buildQs(
  entries: Record<string, string | number | boolean | undefined>,
): string {
  const sp = new URLSearchParams();
  for (const [k, v] of Object.entries(entries)) {
    if (v !== undefined && v !== "") {
      sp.set(k, String(v));
    }
  }
  const s = sp.toString();
  return s ? `?${s}` : "";
}

export function useRelationships(params?: {
  personId?: string;
  relationType?: SocialRelationType;
  minCloseness?: number;
}) {
  return useQuery<RelationshipRecord[], ApiError>({
    queryKey: socialKeys.relationships(params?.personId),
    queryFn: () => {
      const qs = buildQs({
        person_id: params?.personId,
        relation_type: params?.relationType,
        min_closeness: params?.minCloseness,
      });
      return apiRequest<RelationshipRecord[]>(`/api/v1/relationships${qs}`);
    },
  });
}

export function useCreateRelationship() {
  const queryClient = useQueryClient();
  return useMutation<RelationshipRecord, ApiError, CreateRelationshipRequest>({
    mutationFn: (payload) =>
      apiRequest<RelationshipRecord>("/api/v1/relationships", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.all });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useUpdateRelationship() {
  const queryClient = useQueryClient();
  return useMutation<
    RelationshipRecord,
    ApiError,
    { id: string; payload: UpdateRelationshipRequest }
  >({
    mutationFn: ({ id, payload }) =>
      apiRequest<RelationshipRecord>(`/api/v1/relationships/${id}`, {
        method: "PATCH",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.all });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useDeleteRelationship() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (id) =>
      apiRequest<void>(`/api/v1/relationships/${id}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.all });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useCircles() {
  return useQuery<CircleWithCount[], ApiError>({
    queryKey: socialKeys.circles,
    queryFn: () => apiRequest<CircleWithCount[]>("/api/v1/circles"),
  });
}

export function useCreateCircle() {
  const queryClient = useQueryClient();
  return useMutation<CircleWithCount, ApiError, CreateCircleRequest>({
    mutationFn: (payload) =>
      apiRequest<CircleWithCount>("/api/v1/circles", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.circles });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useUpdateCircle() {
  const queryClient = useQueryClient();
  return useMutation<
    CircleWithCount,
    ApiError,
    { id: string; payload: UpdateCircleRequest }
  >({
    mutationFn: ({ id, payload }) =>
      apiRequest<CircleWithCount>(`/api/v1/circles/${id}`, {
        method: "PATCH",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.circles });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useDeleteCircle() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (id) =>
      apiRequest<void>(`/api/v1/circles/${id}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.circles });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useAddCircleMembers() {
  const queryClient = useQueryClient();
  return useMutation<
    PersonCircleLink[],
    ApiError,
    { circleId: string; payload: AddCircleMembersRequest }
  >({
    mutationFn: ({ circleId, payload }) =>
      apiRequest<PersonCircleLink[]>(`/api/v1/circles/${circleId}/members`, {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.circles });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useRemoveCircleMember() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, { circleId: string; personId: string }>({
    mutationFn: ({ circleId, personId }) =>
      apiRequest<void>(`/api/v1/circles/${circleId}/members/${personId}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: socialKeys.circles });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useNetworkGraph(params: NetworkGraphParams = {}) {
  return useQuery<NetworkGraphResponse, ApiError>({
    queryKey: socialKeys.network(params),
    queryFn: () => {
      const qs = buildQs({
        circle_ids:
          params.circleIds && params.circleIds.length > 0
            ? params.circleIds.join(",")
            : undefined,
        include_family: params.includeFamily,
        min_closeness: params.minCloseness,
      });
      return apiRequest<NetworkGraphResponse>(`/api/v1/graph/network${qs}`);
    },
  });
}

export function useShortestPath(params: ShortestPathParams) {
  const enabled = Boolean(params.from && params.to);
  return useQuery<ShortestPathResponse, ApiError>({
    queryKey: socialKeys.path(params),
    queryFn: () => {
      const qs = buildQs({
        from: params.from,
        to: params.to,
        scope: params.scope,
        max_depth: params.maxDepth,
      });
      return apiRequest<ShortestPathResponse>(`/api/v1/graph/path${qs}`);
    },
    enabled,
  });
}

export function useGraphStats() {
  return useQuery<GraphStatsResponse, ApiError>({
    queryKey: socialKeys.stats,
    queryFn: () => apiRequest<GraphStatsResponse>("/api/v1/graph/stats"),
  });
}
