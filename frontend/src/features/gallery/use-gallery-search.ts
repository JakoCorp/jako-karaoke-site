import { useEffect, useEffectEvent, useRef, useState } from "react";
import { useLocation, useNavigate, useSearchParams } from "react-router";

import type { ArtworkSortField } from "@/api/artworks";
import type { SortDir } from "@/api/types";
import { useDebounced } from "@/hooks/use-debounced";
import { ARTWORK_FILTER_FIELDS } from "@/lib/filter-fields";
import {
  addChipValue,
  chipExpressions,
  plainSearchText,
  validateChips,
  type FilterChip,
  type FilterValue,
} from "@/lib/filter-query";
import { createStateCodec } from "@/lib/url-state";

export const PER_PAGE_OPTIONS = [25, 50, 100] as const;
export type PerPage = (typeof PER_PAGE_OPTIONS)[number];

interface SortOption {
  value: string;
  label: string;
  sort: ArtworkSortField;
  sortDir: SortDir;
}

export const SORT_OPTIONS: readonly SortOption[] = [
  { value: "created:desc", label: "Newest", sort: "created", sortDir: "desc" },
  { value: "created:asc", label: "Oldest", sort: "created", sortDir: "asc" },
  {
    value: "favorite_count:desc",
    label: "Most favorited",
    sort: "favorite_count",
    sortDir: "desc",
  },
  { value: "favorite_count:asc", label: "Least favorited", sort: "favorite_count", sortDir: "asc" },
];

const DEFAULT_PER_PAGE: PerPage = 50;
const DEFAULT_SORT: ArtworkSortField = "created";
const DEFAULT_SORT_DIR: SortDir = "desc";

const FILTER_FIELD_KEYS = ARTWORK_FILTER_FIELDS.map((field) => field.key);

interface GalleryState {
  q?: string;
  filters?: FilterChip[];
  sort?: ArtworkSortField;
  sort_dir?: SortDir;
  page?: number;
  per_page?: PerPage;
}

const galleryStateCodec = createStateCodec<GalleryState>({
  compact: (state) => {
    const compact: GalleryState = {};
    if (state.q) compact.q = state.q;
    if (state.filters && state.filters.length > 0) compact.filters = state.filters;
    if (state.sort && state.sort !== DEFAULT_SORT) compact.sort = state.sort;
    if (state.sort_dir && state.sort_dir !== DEFAULT_SORT_DIR) compact.sort_dir = state.sort_dir;
    if (state.page && state.page > 1) compact.page = state.page;
    if (state.per_page && state.per_page !== DEFAULT_PER_PAGE) compact.per_page = state.per_page;
    return compact;
  },
  validate: (parsed) => {
    const state: GalleryState = {};
    if (typeof parsed.q === "string" && parsed.q) state.q = parsed.q;
    const filters = validateChips(parsed.filters, FILTER_FIELD_KEYS);
    if (filters.length > 0) state.filters = filters;
    if (parsed.sort === "created" || parsed.sort === "favorite_count") state.sort = parsed.sort;
    if (parsed.sort_dir === "asc" || parsed.sort_dir === "desc") state.sort_dir = parsed.sort_dir;
    if (typeof parsed.page === "number" && parsed.page >= 1) state.page = Math.floor(parsed.page);
    if (parsed.per_page === 25 || parsed.per_page === 100) state.per_page = parsed.per_page;
    return state;
  },
});

function withState(prev: URLSearchParams, partial: Partial<GalleryState>): URLSearchParams {
  const current = galleryStateCodec.decode(prev.get("query") ?? "");
  const next = galleryStateCodec.toParam({ ...current, ...partial });
  const params = new URLSearchParams(prev);
  if (next) {
    params.set("query", next);
  } else {
    params.delete("query");
  }
  return params;
}

/** Returns the gallery path that lists the artworks with `value` in `field`. */
export function galleryPathFor(field: string, { id, name }: FilterValue): string {
  const param = galleryStateCodec.toParam({
    filters: [{ field, exclude: false, values: [{ id, name }] }],
  });
  return `/gallery?query=${param ?? ""}`;
}

/**
 * Search text, filters, sort and paging of the gallery, kept in the encoded `query` search param.
 *
 * Changes update the current page, or open `resultsPath` with the new search when the current
 * page is another one, such as an artwork. `params` can be passed straight to the artworks query.
 */
export function useGallerySearch(resultsPath?: string) {
  const [searchParams, setSearchParams] = useSearchParams();
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const state = galleryStateCodec.decode(searchParams.get("query") ?? "");

  const q = state.q ?? "";
  const filters = state.filters ?? [];
  const sort = state.sort ?? DEFAULT_SORT;
  const sortDir = state.sort_dir ?? DEFAULT_SORT_DIR;
  const page = state.page ?? 1;
  const perPage = state.per_page ?? DEFAULT_PER_PAGE;

  function update(partial: Partial<GalleryState>, replace = false) {
    if (resultsPath !== undefined && resultsPath !== pathname) {
      void navigate({ pathname: resultsPath, search: withState(searchParams, partial).toString() });
      return;
    }
    setSearchParams((prev) => withState(prev, partial), { replace });
  }

  function setQ(next: string) {
    update({ q: next || undefined, page: undefined }, true);
  }

  function setFilters(next: FilterChip[]) {
    update({ filters: next, page: undefined });
  }

  /** Narrows the results by `value`, keeping the current filters. */
  function addFilter(field: string, exclude: boolean, value: FilterValue) {
    setFilters(
      exclude
        ? addChipValue(filters, field, true, value)
        : [...filters, { field, exclude: false, values: [value] }],
    );
  }

  function setSort(option: SortOption) {
    update({ sort: option.sort, sort_dir: option.sortDir, page: undefined });
  }

  function setPage(nextPage: number) {
    update({ page: nextPage });
  }

  function setPerPage(nextPerPage: PerPage) {
    update({ per_page: nextPerPage, page: undefined });
  }

  /** Returns the path of an artwork page that keeps the current search. */
  function artworkPath(id: string): string {
    const param = galleryStateCodec.toParam(state);
    return param ? `/artwork/${id}?query=${param}` : `/artwork/${id}`;
  }

  return {
    q,
    filters,
    sortValue: `${sort}:${sortDir}`,
    page,
    perPage,
    setQ,
    setFilters,
    addFilter,
    setSort,
    setPage,
    setPerPage,
    artworkPath,
    params: {
      q: q || undefined,
      filter: filters.length > 0 ? chipExpressions(filters) : undefined,
      sort,
      sort_dir: sortDir,
      page,
      per_page: perPage,
    },
  };
}

/**
 * Text typed into the gallery search box. It is passed to `setQ` once typing pauses, and follows
 * `q` when that changes elsewhere, such as on back navigation.
 */
export function useGallerySearchText(q: string, setQ: (next: string) => void) {
  const [inputValue, setInputValue] = useState(q);
  const debouncedInput = useDebounced(inputValue);
  const lastSyncedQ = useRef(q);
  const commit = useEffectEvent(setQ);

  useEffect(() => {
    if (q === lastSyncedQ.current) return;
    lastSyncedQ.current = q;
    setInputValue(q);
  }, [q]);

  const debouncedQ = plainSearchText(debouncedInput, FILTER_FIELD_KEYS).trim();

  useEffect(() => {
    if (debouncedQ === lastSyncedQ.current) return;
    lastSyncedQ.current = debouncedQ;
    commit(debouncedQ);
  }, [debouncedQ]);

  return { inputValue, setInputValue };
}
