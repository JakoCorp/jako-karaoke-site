import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ensureOk, unwrap } from "@/api/client";
import { loadingScreensApi } from "@/api/loading-screens";
import { applyAll } from "@/lib/staging";

export const loadingScreenKeys = {
  all: () => ["loading-screens"] as const,
};

export function useLoadingScreens() {
  return useQuery({
    queryKey: loadingScreenKeys.all(),
    queryFn: async () => unwrap(await loadingScreensApi.list()),
  });
}

export function useUploadLoadingScreens() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (files: File[]) => applyAll(files, loadingScreensApi.upload),
    onSettled: () => queryClient.invalidateQueries({ queryKey: loadingScreenKeys.all() }),
  });
}

export function useDeleteLoadingScreen() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (assetId: string) => {
      ensureOk(await loadingScreensApi.delete(assetId));
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: loadingScreenKeys.all() }),
  });
}
