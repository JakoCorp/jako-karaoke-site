import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ensureOk, unwrap } from "@/api/client";
import { pagesApi, type PageCategory, type PageSummary } from "@/api/pages";
import { errorMessage } from "@/lib/error-message";
import { toast } from "@/lib/toast";

export const pageKeys = {
  all: () => ["pages"] as const,
  list: (category: PageCategory) => ["pages", "list", category] as const,
  detail: (id: string) => ["pages", "detail", id] as const,
};

export function usePages(category: PageCategory) {
  return useQuery({
    queryKey: pageKeys.list(category),
    queryFn: async () => unwrap(await pagesApi.list(category)),
  });
}

export function usePage(id: string) {
  return useQuery({
    queryKey: pageKeys.detail(id),
    queryFn: async () => unwrap(await pagesApi.get(id)),
  });
}

/** Reorders the pages of a category, updating the cached list at once. */
export function useReorderPages(category: PageCategory) {
  const queryClient = useQueryClient();
  const queryKey = pageKeys.list(category);

  return useMutation({
    mutationFn: async (pages: PageSummary[]) => {
      ensureOk(await pagesApi.reorder({ category, page_ids: pages.map((page) => page.id) }));
    },
    onMutate: async (pages) => {
      await queryClient.cancelQueries({ queryKey });
      queryClient.setQueryData<PageSummary[]>(queryKey, pages);
    },
    onError: (error) => {
      toast.error("Could not reorder pages", {
        description: errorMessage(error, "Something went wrong."),
      });
    },
    onSettled: async () => {
      await queryClient.invalidateQueries({ queryKey });
    },
  });
}
