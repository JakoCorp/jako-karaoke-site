import { Pagination } from "@/components/pagination";
import { useArtworks, useFavoriteArtworks } from "@/hooks/api/artworks";

import { PER_PAGE_OPTIONS, SORT_OPTIONS, useGallerySearch } from "../use-gallery-search";
import { MasonryGrid } from "./masonry-grid";
import { PageTagList } from "./page-tag-list";

interface Props {
  /** ID of the user whose favorites to list. Every artwork is listed when absent. */
  favoritesOf?: string;
}

/** The artworks matching the search, with their tags in the rail. */
export function ArtworkResults({ favoritesOf }: Props) {
  const search = useGallerySearch();

  const allArtworks = useArtworks(search.params, favoritesOf === undefined);
  const favoriteArtworks = useFavoriteArtworks(favoritesOf ?? null, search.params);
  const { data, isLoading } = favoritesOf === undefined ? allArtworks : favoriteArtworks;

  const total = data?.total ?? 0;
  const totalPages = Math.max(1, Math.ceil(total / search.perPage));
  const emptyText =
    favoritesOf !== undefined && !search.q && search.filters.length === 0
      ? "No favorite artwork yet."
      : "No artwork found.";

  return (
    <>
      <aside className="gallery-rail" aria-label="Tags">
        <PageTagList groups={data?.tags ?? []} filters={search.filters} onAdd={search.addFilter} />
      </aside>

      <div className="gallery-main">
        <div className="gallery-meta">
          <span>
            {isLoading ? (
              "Loading…"
            ) : (
              <>
                {total.toLocaleString()} result{total !== 1 ? "s" : ""}
                {search.q && <> for &ldquo;{search.q}&rdquo;</>}
              </>
            )}
          </span>
          <div className="flex items-center gap-4">
            <label className="search-per-page-label">
              Sort{" "}
              <select
                className="search-per-page-select"
                value={search.sortValue}
                onChange={(event) => {
                  const option = SORT_OPTIONS.find(
                    (candidate) => candidate.value === event.target.value,
                  );
                  if (option !== undefined) search.setSort(option);
                }}
                aria-label="Sort artwork"
              >
                {SORT_OPTIONS.map((option) => (
                  <option key={option.value} value={option.value}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="search-per-page-label">
              Show{" "}
              <select
                className="search-per-page-select"
                value={search.perPage}
                onChange={(event) => {
                  const value = parseInt(event.target.value, 10);
                  const option = PER_PAGE_OPTIONS.find((candidate) => candidate === value);
                  if (option !== undefined) search.setPerPage(option);
                }}
                aria-label="Results per page"
              >
                {PER_PAGE_OPTIONS.map((option) => (
                  <option key={option} value={option}>
                    {option}
                  </option>
                ))}
              </select>
            </label>
          </div>
        </div>

        <MasonryGrid artworks={data?.items ?? []} artworkPath={search.artworkPath} />
        {!isLoading && data?.items.length === 0 && <div className="search-empty">{emptyText}</div>}

        <Pagination page={search.page} totalPages={totalPages} onPageChange={search.setPage} />
      </div>
    </>
  );
}
