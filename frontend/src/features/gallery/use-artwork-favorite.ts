import { useIsFavoriteArtwork, useSetFavoriteArtwork } from "@/hooks/api/artworks";
import { toast } from "@/lib/toast";
import { useAuthStore } from "@/store/auth";

interface ArtworkFavoriteAction {
  isFavorite: boolean;
  label: string;
  toggle: () => void;
}

/** Whether the signed in user has favorited the artwork, and a function to toggle it. */
export function useArtworkFavoriteAction(artworkId: string): ArtworkFavoriteAction {
  const userId = useAuthStore((state) => state.user?.id ?? null);
  const isFavorite = useIsFavoriteArtwork(userId, artworkId);
  const setFavorite = useSetFavoriteArtwork();

  return {
    isFavorite,
    label: isFavorite ? "Remove from favorites" : "Add to favorites",
    toggle: () => {
      if (userId === null) {
        toast.info("Sign in to favorite artwork");
        return;
      }
      setFavorite.mutate({ userId, artworkId, favorite: !isFavorite });
    },
  };
}
