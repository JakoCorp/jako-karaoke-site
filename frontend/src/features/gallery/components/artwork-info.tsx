import { InfoIcon } from "@phosphor-icons/react";

import type { ArtworkResponse } from "@/api/artworks";

import { useArtworkFavoriteAction } from "../use-artwork-favorite";
import { RailGroup } from "./rail-group";

interface Props {
  artwork: ArtworkResponse;
}

/** The size, favorites and source of an artwork. */
export function ArtworkInfo({ artwork }: Props) {
  const favorite = useArtworkFavoriteAction(artwork.id);
  const sourceUrl = artwork.original.source_url;
  const size =
    artwork.media === "image" && artwork.width && artwork.height
      ? `${String(artwork.width)} × ${String(artwork.height)}`
      : null;

  return (
    <RailGroup title="Information" icon={InfoIcon}>
      {size && (
        <li className="gallery-info-row">
          <span className="text-fg-muted">Size:</span>
          {size}
        </li>
      )}
      <li className="gallery-rail-row">
        <span className="text-fg-muted">Favorites:</span>
        <button
          type="button"
          className="gallery-rail-name aria-pressed:text-favorite"
          title={favorite.label}
          aria-pressed={favorite.isFavorite}
          onClick={favorite.toggle}
        >
          {artwork.favorite_count.toLocaleString()}
        </button>
      </li>
      {sourceUrl && (
        <li className="gallery-rail-row">
          <span className="text-fg-muted">Source:</span>
          <a
            href={sourceUrl}
            target="_blank"
            rel="noreferrer noopener"
            className="gallery-rail-name"
            title={sourceUrl}
          >
            {sourceUrl}
          </a>
        </li>
      )}
    </RailGroup>
  );
}
