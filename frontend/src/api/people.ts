import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ApiError,
  apiRequest,
  type CreatePersonRequest,
  type FamilyGraphResponse,
  type PaginatedPeopleResponse,
  type Person,
  type PersonDetailResponse,
  type QuickFamilyRequest,
  type QuickFamilyResponse,
  type UpdatePersonRequest,
} from "./client";

export interface PeopleListParams {
  q?: string;
  circleId?: string;
  isLiving?: boolean;
  limit?: number;
  offset?: number;
}

export interface FamilyGraphParams {
  rootPersonId?: string;
  upDepth?: number;
  downDepth?: number;
}

export const peopleKeys = {
  all: ["people"] as const,
  list: (params: PeopleListParams) => ["people", "list", params] as const,
  detail: (id: string) => ["people", "detail", id] as const,
};

export const graphKeys = {
  all: ["graph"] as const,
  family: (params: FamilyGraphParams) => ["graph", "family", params] as const,
};

function buildQueryString(
  entries: Record<string, string | number | boolean | undefined>,
): string {
  const sp = new URLSearchParams();
  for (const [k, v] of Object.entries(entries)) {
    if (v !== undefined && v !== "") {
      sp.set(k, String(v));
    }
  }
  const qs = sp.toString();
  return qs ? `?${qs}` : "";
}

export function usePeopleList(params: PeopleListParams = {}, enabled = true) {
  return useQuery<PaginatedPeopleResponse, ApiError>({
    queryKey: peopleKeys.list(params),
    queryFn: () => {
      const qs = buildQueryString({
        q: params.q,
        circle_id: params.circleId,
        is_living: params.isLiving,
        limit: params.limit,
        offset: params.offset,
      });
      return apiRequest<PaginatedPeopleResponse>(`/api/v1/people${qs}`);
    },
    enabled,
  });
}

export function usePersonDetail(personId: string | undefined) {
  return useQuery<PersonDetailResponse, ApiError>({
    queryKey: peopleKeys.detail(personId ?? ""),
    queryFn: () =>
      apiRequest<PersonDetailResponse>(`/api/v1/people/${personId}`),
    enabled: Boolean(personId),
  });
}

export function useFamilyGraph(params: FamilyGraphParams = {}) {
  return useQuery<FamilyGraphResponse, ApiError>({
    queryKey: graphKeys.family(params),
    queryFn: () => {
      const qs = buildQueryString({
        root_person_id: params.rootPersonId,
        up_depth: params.upDepth,
        down_depth: params.downDepth,
      });
      return apiRequest<FamilyGraphResponse>(`/api/v1/graph/family${qs}`);
    },
  });
}

export function useCreatePerson() {
  const queryClient = useQueryClient();
  return useMutation<Person, ApiError, CreatePersonRequest>({
    mutationFn: (payload) =>
      apiRequest<Person>("/api/v1/people", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useUpdatePerson() {
  const queryClient = useQueryClient();
  return useMutation<
    Person,
    ApiError,
    { id: string; payload: UpdatePersonRequest }
  >({
    mutationFn: ({ id, payload }) =>
      apiRequest<Person>(`/api/v1/people/${id}`, {
        method: "PATCH",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useDeletePerson() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (id) =>
      apiRequest<void>(`/api/v1/people/${id}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useQuickFamily() {
  const queryClient = useQueryClient();
  return useMutation<
    QuickFamilyResponse,
    ApiError,
    { anchorId: string; payload: QuickFamilyRequest }
  >({
    mutationFn: ({ anchorId, payload }) =>
      apiRequest<QuickFamilyResponse>(
        `/api/v1/people/${anchorId}/quick-family`,
        {
          method: "POST",
          body: JSON.stringify(payload),
        },
      ),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useRemoveUnionChild() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, { unionId: string; childId: string }>({
    mutationFn: ({ unionId, childId }) =>
      apiRequest<void>(`/api/v1/unions/${unionId}/children/${childId}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useDeleteUnion() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (unionId) =>
      apiRequest<void>(`/api/v1/unions/${unionId}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}
