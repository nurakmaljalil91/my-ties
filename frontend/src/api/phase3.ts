import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ApiError,
  apiRequest,
  type CreateLifeEventRequest,
  type ExportBundle,
  type ImportSummary,
  type LifeEventWithParticipants,
  type Person,
} from "./client";
import { graphKeys, peopleKeys } from "./people";
import { socialKeys } from "./social";

export const eventKeys = {
  all: ["events"] as const,
  list: (personId?: string) => ["events", "list", personId ?? "all"] as const,
};

export function useUploadAvatar() {
  const queryClient = useQueryClient();
  return useMutation<Person, ApiError, { personId: string; file: File }>({
    mutationFn: ({ personId, file }) => {
      const formData = new FormData();
      formData.append("file", file);
      return apiRequest<Person>(`/api/v1/people/${personId}/avatar`, {
        method: "POST",
        body: formData,
      });
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useDeleteAvatar() {
  const queryClient = useQueryClient();
  return useMutation<Person, ApiError, string>({
    mutationFn: (personId) =>
      apiRequest<Person>(`/api/v1/people/${personId}/avatar`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
    },
  });
}

export function useLifeEvents(personId?: string) {
  return useQuery<LifeEventWithParticipants[], ApiError>({
    queryKey: eventKeys.list(personId),
    queryFn: () => {
      const qs = personId ? `?person_id=${encodeURIComponent(personId)}` : "";
      return apiRequest<LifeEventWithParticipants[]>(`/api/v1/events${qs}`);
    },
  });
}

export function useCreateLifeEvent() {
  const queryClient = useQueryClient();
  return useMutation<
    LifeEventWithParticipants,
    ApiError,
    CreateLifeEventRequest
  >({
    mutationFn: (payload) =>
      apiRequest<LifeEventWithParticipants>("/api/v1/events", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: eventKeys.all });
    },
  });
}

export function useDeleteLifeEvent() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (eventId) =>
      apiRequest<void>(`/api/v1/events/${eventId}`, {
        method: "DELETE",
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: eventKeys.all });
    },
  });
}

export function useImportJson() {
  const queryClient = useQueryClient();
  return useMutation<ImportSummary, ApiError, ExportBundle>({
    mutationFn: (bundle) =>
      apiRequest<ImportSummary>("/api/v1/data/import/json", {
        method: "POST",
        body: JSON.stringify(bundle),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
      void queryClient.invalidateQueries({ queryKey: socialKeys.all });
      void queryClient.invalidateQueries({ queryKey: eventKeys.all });
    },
  });
}

export function useImportGedcom() {
  const queryClient = useQueryClient();
  return useMutation<ImportSummary, ApiError, string>({
    mutationFn: (gedcom) =>
      apiRequest<ImportSummary>("/api/v1/data/import/gedcom", {
        method: "POST",
        body: JSON.stringify({ gedcom }),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: peopleKeys.all });
      void queryClient.invalidateQueries({ queryKey: graphKeys.all });
      void queryClient.invalidateQueries({ queryKey: socialKeys.all });
    },
  });
}

export async function downloadFileExport(
  url: string,
  fallbackFilename: string,
): Promise<void> {
  const res = await fetch(url, { credentials: "include" });
  if (!res.ok) {
    throw new Error(`Export failed (${res.status})`);
  }
  const blob = await res.blob();
  const objectUrl = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = objectUrl;
  a.download = fallbackFilename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(objectUrl);
}
