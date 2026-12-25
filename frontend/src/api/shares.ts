import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ApiError,
  apiRequest,
  type CreateShareLinkRequest,
  type PublicShareResponse,
  type ShareContributionRecord,
  type ShareLinkWithCounts,
  type SubmitContributionRequest,
} from "./client";
import { graphKeys, peopleKeys } from "./people";

export const shareKeys = {
  all: ["shares"] as const,
  list: ["shares", "list"] as const,
  contributions: (shareId: string) =>
    ["shares", "contributions", shareId] as const,
  publicView: (token: string) => ["public-share", token] as const,
};

export function useShareLinks(enabled = true) {
  return useQuery<ShareLinkWithCounts[], ApiError>({
    queryKey: shareKeys.list,
    queryFn: () => apiRequest<ShareLinkWithCounts[]>("/api/v1/shares"),
    enabled,
  });
}

export function useCreateShareLink() {
  const queryClient = useQueryClient();
  return useMutation<ShareLinkWithCounts, ApiError, CreateShareLinkRequest>({
    mutationFn: (payload) =>
      apiRequest<ShareLinkWithCounts>("/api/v1/shares", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: shareKeys.all });
    },
  });
}

export function useRevokeShareLink() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (shareId) =>
      apiRequest<void>(`/api/v1/shares/${shareId}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: shareKeys.all });
    },
  });
}

export function useShareContributions(shareId: string | undefined) {
  return useQuery<ShareContributionRecord[], ApiError>({
    queryKey: shareKeys.contributions(shareId ?? ""),
    queryFn: () =>
      apiRequest<ShareContributionRecord[]>(
        `/api/v1/shares/${shareId}/contributions`,
      ),
    enabled: Boolean(shareId),
  });
}

export function useApproveContribution() {
  const queryClient = useQueryClient();
  return useMutation<
    ShareContributionRecord,
    ApiError,
    { shareId: string; contribId: string }
  >({
    mutationFn: ({ shareId, contribId }) =>
      apiRequest<ShareContributionRecord>(
        `/api/v1/shares/${shareId}/contributions/${contribId}/approve`,
        { method: "POST" },
      ),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: shareKeys.all });
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useDismissContribution() {
  const queryClient = useQueryClient();
  return useMutation<
    ShareContributionRecord,
    ApiError,
    { shareId: string; contribId: string }
  >({
    mutationFn: ({ shareId, contribId }) =>
      apiRequest<ShareContributionRecord>(
        `/api/v1/shares/${shareId}/contributions/${contribId}/dismiss`,
        { method: "POST" },
      ),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: shareKeys.all });
    },
  });
}

export function usePublicShare(token: string) {
  return useQuery<PublicShareResponse, ApiError>({
    queryKey: shareKeys.publicView(token),
    queryFn: () =>
      apiRequest<PublicShareResponse>(
        `/api/v1/public/shares/${encodeURIComponent(token)}`,
      ),
    retry: false,
  });
}

export function useSubmitContribution(token: string) {
  return useMutation<
    ShareContributionRecord,
    ApiError,
    SubmitContributionRequest
  >({
    mutationFn: (payload) =>
      apiRequest<ShareContributionRecord>(
        `/api/v1/public/shares/${encodeURIComponent(token)}/contributions`,
        {
          method: "POST",
          body: JSON.stringify(payload),
        },
      ),
  });
}
