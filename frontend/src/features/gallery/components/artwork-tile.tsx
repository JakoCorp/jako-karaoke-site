import { HeartIcon, PlayIcon } from "@phosphor-icons/react";
import { Link } from "react-router";

import type { ArtworkSummary } from "@/api/artworks";

import { aspectRatio } from "../lib/masonry";
import { useArtworkFavoriteAction } from "../use-artwork-favorite";

interface Props {
  artwork: ArtworkSummary;
  /** Path of the artwork page. */
  to: string;
}

/** A thumbnail that opens the artwork, with a heart to favorite it. Videos show a play mark. */
export function ArtworkTile({ artwork, to }: Props) {
  const favorite = useArtworkFavoriteAction(artwork.id);
  const title = artwork.title ?? "Untitled artwork";

  return (
    <div className="gallery-tile">
      <Link to={to} className="gallery-tile-link" style={{ aspectRatio: aspectRatio(artwork) }}>
        {artwork.thumbnail_url ? (
          <img
            src={artwork.thumbnail_url}
            alt={title}
            loading="lazy"
            className="gallery-tile-image"
          />
        ) : (
          <span className="avatar-placeholder size-full">
            <PlayIcon size={32} weight="fill" aria-hidden="true" />
            <span className="sr-only">{title}</span>
          </span>
        )}
      </Link>
      {artwork.media !== "image" && artwork.thumbnail_url && (
        <PlayIcon size={16} weight="fill" className="gallery-tile-badge" aria-hidden="true" />
      )}
      <button
        type="button"
        className="gallery-tile-favorite"
        aria-label={`Favorite ${title}`}
        aria-pressed={favorite.isFavorite}
        onClick={favorite.toggle}
      >
        <HeartIcon size={16} weight={favorite.isFavorite ? "fill" : "regular"} />
      </button>
    </div>
  );
}
