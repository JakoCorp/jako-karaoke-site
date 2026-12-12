import {
  keepPreviousData,
  queryOptions,
  useInfiniteQuery,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import { artworksApi } from "@/api/artworks";
import type { ArtworkListParams } from "@/api/artworks";
import { ensureOk, unwrap } from "@/api/client";
import type { WithoutPaging } from "@/api/types";
import { usersApi } from "@/api/users";
import type { FavoriteArtworkListParams } from "@/api/users";
import { errorMessage } from "@/lib/error-message";
import { toast } from "@/lib/toast";

export const artworkKeys = {
  all: () => ["artworks"] as const,
  list: (params?: ArtworkListParams) => ["artworks", "list", params] as const,
  detail: (id: string) => ["artworks", "detail", id] as const,
  favorites: (userId: string) => ["artworks", "favorites", userId] as const,
  favoriteList: (userId: string, params?: FavoriteArtworkListParams) =>
    ["artworks", "favorites", userId, "list", params] as const,
  favoriteIds: (userId: string) => ["artworks", "favorites", userId, "ids"] as const,
};

function favoriteIdsQueryOptions(userId: string | null) {
  return queryOptions({
    queryKey: artworkKeys.favoriteIds(userId ?? ""),
    queryFn: async () => unwrap(await usersApi.listFavoriteArtworkIds(userId!)),
    enabled: !!userId,
  });
}

export function useArtworks(params?: ArtworkListParams, enabled = true) {
  return useQuery({
    queryKey: artworkKeys.list(params),
    queryFn: async () => unwrap(await artworksApi.list(params)),
    placeholderData: keepPreviousData,
    enabled,
  });
}

export function useArtwork(id: string, enabled = true) {
  return useQuery({
    queryKey: artworkKeys.detail(id),
    queryFn: async () => unwrap(await artworksApi.get(id)),
    enabled,
  });
}

/** The artworks a user has favorited. Pass a null user to skip the request. */
export function useFavoriteArtworks(userId: string | null, params?: FavoriteArtworkListParams) {
  return useQuery({
    queryKey: artworkKeys.favoriteList(userId ?? "", params),
    queryFn: async () => unwrap(await usersApi.listFavoriteArtworks(userId!, params)),
    placeholderData: keepPreviousData,
    enabled: !!userId,
  });
}

/** Whether the user has favorited an artwork. Tiles share one cached list of the user's favorite IDs. */
export function useIsFavoriteArtwork(userId: string | null, artworkId: string): boolean {
  const { data } = useQuery({
    ...favoriteIdsQueryOptions(userId),
    select: (ids) => ids.includes(artworkId),
  });
  return data ?? false;
}

/** Adds or removes an artwork from a user's favorites, updating the cached IDs at once. */
export function useSetFavoriteArtwork() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({
      userId,
      artworkId,
      favorite,
    }: {
      userId: string;
      artworkId: string;
      favorite: boolean;
    }) => {
      ensureOk(
        favorite
          ? await usersApi.addFavoriteArtwork(userId, artworkId)
          : await usersApi.removeFavoriteArtwork(userId, artworkId),
      );
    },
    onMutate: async ({ userId, artworkId, favorite }) => {
      const queryKey = artworkKeys.favoriteIds(userId);
      await queryClient.cancelQueries({ queryKey });
      queryClient.setQueryData<string[]>(queryKey, (ids) => {
        if (!ids) return ids;
        const others = ids.filter((id) => id !== artworkId);
        return favorite ? [...others, artworkId] : others;
      });
    },
    onError: (error) => {
      toast.error("Could not update favorite", {
        description: errorMessage(error, "Something went wrong."),
      });
    },
    onSettled: async (_data, _error, { userId, artworkId }) => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: artworkKeys.favorites(userId) }),
        queryClient.invalidateQueries({ queryKey: artworkKeys.detail(artworkId) }),
      ]);
    },
  });
}

/** Infinite scroll query for the admin artworks list. Appends pages as the user scrolls. */
export function useInfiniteArtworks(params?: WithoutPaging<ArtworkListParams>) {
  const ARTWORKS_PER_PAGE = 50;

  return useInfiniteQuery({
    queryKey: ["artworks", "infinite", params],
    queryFn: async ({ pageParam }) =>
      unwrap(await artworksApi.list({ ...params, page: pageParam, per_page: ARTWORKS_PER_PAGE })),
    initialPageParam: 1,
    getNextPageParam: (lastPage, allPages) => {
      const fetched = allPages.length * ARTWORKS_PER_PAGE;
      return fetched < lastPage.total ? allPages.length + 1 : undefined;
    },
  });
}
