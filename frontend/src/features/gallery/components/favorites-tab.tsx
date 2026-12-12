import { ArtworkResults } from "./artwork-results";
import { GalleryFrame } from "./gallery-frame";

interface Props {
  userId: string;
}

export function FavoriteArtworksTab({ userId }: Props) {
  return (
    <GalleryFrame>
      <ArtworkResults favoritesOf={userId} />
    </GalleryFrame>
  );
}
