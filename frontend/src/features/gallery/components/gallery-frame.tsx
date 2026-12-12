import type { ReactNode } from "react";

import { FilterInput } from "@/components/filter-input/filter-input";
import { useFilterCatalog } from "@/hooks/api/filter-catalog";
import { ARTWORK_FILTER_FIELDS } from "@/lib/filter-fields";

import { useGallerySearch, useGallerySearchText } from "../use-gallery-search";

interface Props {
  /** Path of the results page, opened when searching from another page. */
  resultsPath?: string;
  /** The rail and the main column. */
  children: ReactNode;
}

/** Gallery layout with the search box at the top of a left rail. */
export function GalleryFrame({ resultsPath, children }: Props) {
  const search = useGallerySearch(resultsPath);
  const text = useGallerySearchText(search.q, search.setQ);
  const { data: catalog = [] } = useFilterCatalog("artworks");

  return (
    <div className="gallery-layout">
      <div className="gallery-search">
        <FilterInput
          fields={ARTWORK_FILTER_FIELDS}
          chips={search.filters}
          onChipsChange={search.setFilters}
          text={text.inputValue}
          onTextChange={text.setInputValue}
          catalog={catalog}
          placeholder="Search by title, tag or illustrator…"
          ariaLabel="Search artwork"
        />
      </div>
      {children}
    </div>
  );
}
