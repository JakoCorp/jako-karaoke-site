import { MinusIcon } from "@phosphor-icons/react";

import type { ArtworkTagGroup } from "@/api/artworks";
import { ARTWORK_FILTER_FIELDS } from "@/lib/filter-fields";
import { fieldHasValue, type FilterChip, type FilterValue } from "@/lib/filter-query";

import { RailGroup } from "./rail-group";

interface Props {
  groups: readonly ArtworkTagGroup[];
  /** Current filters. Values already included are left out since every result has them. */
  filters: readonly FilterChip[];
  onAdd: (field: string, exclude: boolean, value: FilterValue) => void;
}

/** The illustrators and tags of the artworks on the page. Picking one narrows the results. */
export function PageTagList({ groups, filters, onAdd }: Props) {
  return groups.map((group) => {
    const field = ARTWORK_FILTER_FIELDS.find((candidate) => candidate.key === group.field);
    const values = group.values.filter(
      (value) => !fieldHasValue(filters, group.field, false, value.id),
    );
    if (!field || values.length === 0) return null;

    return (
      <RailGroup key={group.field} title={field.label} icon={field.icon}>
        {values.map((value) => {
          const filterValue = { id: value.id, name: value.name };
          return (
            <li key={value.id} className="gallery-rail-row">
              <button
                type="button"
                className="gallery-rail-name"
                title={value.name}
                onClick={() => {
                  onAdd(group.field, false, filterValue);
                }}
              >
                {value.name}
              </button>
              <span className="gallery-rail-count">{value.count.toLocaleString()}</span>
              <button
                type="button"
                className="gallery-rail-exclude"
                aria-label={`Exclude ${value.name}`}
                onClick={() => {
                  onAdd(group.field, true, filterValue);
                }}
              >
                <MinusIcon size={12} weight="bold" aria-hidden="true" />
              </button>
            </li>
          );
        })}
      </RailGroup>
    );
  });
}
