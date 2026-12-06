import type { ArtworkSummary } from "@/api/artworks";

import { layoutMasonry } from "../lib/masonry";
import { useColumnCount } from "../use-column-count";
import { ArtworkTile } from "./artwork-tile";

interface Props {
  artworks: readonly ArtworkSummary[];
  /** Returns the path a tile opens. */
  artworkPath: (id: string) => string;
}

/** A masonry grid of artwork thumbnails. */
export function MasonryGrid({ artworks, artworkPath }: Props) {
  const { gridRef, columnCount } = useColumnCount();
  const columns = layoutMasonry(artworks, columnCount);

  return (
    <div ref={gridRef} className="gallery-grid">
      {columns.map((column, columnIndex) => (
        <div key={columnIndex} className="gallery-column">
          {column.map((artwork) => (
            <ArtworkTile key={artwork.id} artwork={artwork} to={artworkPath(artwork.id)} />
          ))}
        </div>
      ))}
    </div>
  );
}
