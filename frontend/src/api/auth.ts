import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ApiError,
  apiRequest,
  type AuthUserResponse,
  type LoginRequest,
  type RegisterRequest,
} from "./client";

export const authKeys = {
  me: ["auth", "me"] as const,
};

export function useCurrentUser() {
  return useQuery<AuthUserResponse | null, ApiError>({
    queryKey: authKeys.me,
    queryFn: async () => {
      try {
        return await apiRequest<AuthUserResponse>("/api/v1/auth/me");
      } catch (err) {
        if (err instanceof ApiError && err.status === 401) {
          return null;
        }
        throw err;
      }
    },
    retry: false,
    staleTime: 5 * 60 * 1000,
  });
}

export function useLogin() {
  const queryClient = useQueryClient();
  return useMutation<AuthUserResponse, ApiError, LoginRequest>({
    mutationFn: (payload) =>
      apiRequest<AuthUserResponse>("/api/v1/auth/login", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: (user) => {
      queryClient.setQueryData(authKeys.me, user);
    },
  });
}

export function useRegister() {
  const queryClient = useQueryClient();
  return useMutation<AuthUserResponse, ApiError, RegisterRequest>({
    mutationFn: (payload) =>
      apiRequest<AuthUserResponse>("/api/v1/auth/register", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    onSuccess: (user) => {
      queryClient.setQueryData(authKeys.me, user);
    },
  });
}

export function useLogout() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, void>({
    mutationFn: () =>
      apiRequest<void>("/api/v1/auth/logout", {
        method: "POST",
      }),
    onSuccess: () => {
      queryClient.setQueryData(authKeys.me, null);
      queryClient.clear();
    },
  });
}
