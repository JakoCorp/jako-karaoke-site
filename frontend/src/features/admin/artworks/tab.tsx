import { PlayIcon } from "@phosphor-icons/react";
import { useRef, useState } from "react";

import { ARTWORK_MEDIA_LABELS } from "@/api/artworks";
import { useInfiniteArtworks } from "@/hooks/api/artworks";
import { useDebounced } from "@/hooks/use-debounced";
import { useInfiniteSentinel } from "@/hooks/use-infinite-sentinel";

import { ArtworkDetailPanel } from "./detail";
import { ArtworkUploadPanel } from "./upload-panel";

export function ArtworksAdminTab() {
  const [searchInput, setSearchInput] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [uploading, setUploading] = useState(false);

  const debouncedQuery = useDebounced(searchInput.trim());

  const scrollContainerRef = useRef<HTMLUListElement>(null);

  const {
    data: artworkPages,
    isLoading: artworksLoading,
    isFetchingNextPage,
    hasNextPage,
    fetchNextPage,
  } = useInfiniteArtworks({ q: debouncedQuery || undefined });
  const sentinelRef = useInfiniteSentinel<HTMLLIElement>({
    hasNextPage,
    isFetchingNextPage,
    fetchNextPage,
    scrollContainerRef,
  });

  const artworks = artworkPages?.pages.flatMap((page) => page.items) ?? [];

  return (
    <div className="admin-layout">
      <div className="admin-panel">
        <div className="admin-panel-header">
          <input
            type="search"
            className="form-input flex-1"
            placeholder="Search artworks…"
            value={searchInput}
            onChange={(event) => {
              setSearchInput(event.target.value);
            }}
            aria-label="Search artworks"
          />
          <button
            className="btn btn-primary"
            onClick={() => {
              setSelectedId(null);
              setUploading(true);
            }}
          >
            Upload
          </button>
        </div>
        <ul ref={scrollContainerRef} className="admin-user-list">
          {artworksLoading && <li className="admin-empty">Loading…</li>}
          {!artworksLoading && artworks.length === 0 && (
            <li className="admin-empty">No artworks found.</li>
          )}
          {artworks.map((artwork) => (
            <li key={artwork.id}>
              <button
                className={
                  selectedId === artwork.id && !uploading
                    ? "admin-artwork-row admin-user-item admin-user-item--active"
                    : "admin-artwork-row admin-user-item"
                }
                onClick={() => {
                  setUploading(false);
                  setSelectedId(artwork.id);
                }}
              >
                {artwork.thumbnail_url ? (
                  <img
                    src={artwork.thumbnail_url}
                    alt=""
                    className="admin-image-thumb"
                    loading="lazy"
                  />
                ) : (
                  <span className="avatar-placeholder admin-image-thumb">
                    <PlayIcon weight="fill" aria-hidden="true" />
                  </span>
                )}
                <div className="admin-item-title">{artwork.title ?? "Untitled"}</div>
                <div className="admin-item-sub">{ARTWORK_MEDIA_LABELS[artwork.media]}</div>
              </button>
            </li>
          ))}
          <li ref={sentinelRef} />
          {isFetchingNextPage && <li className="admin-empty">Loading more…</li>}
        </ul>
      </div>

      <div className="admin-panel">
        {uploading ? (
          <ArtworkUploadPanel
            onClose={() => {
              setUploading(false);
            }}
            onOpen={(id) => {
              setUploading(false);
              setSelectedId(id);
            }}
          />
        ) : selectedId !== null ? (
          <ArtworkDetailPanel
            key={selectedId}
            artworkId={selectedId}
            onClose={() => {
              setSelectedId(null);
            }}
          />
        ) : (
          <p className="admin-empty">Select an artwork to view details.</p>
        )}
      </div>
    </div>
  );
}
