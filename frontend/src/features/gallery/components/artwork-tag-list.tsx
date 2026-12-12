import { Link } from "react-router";

import type { ArtworkResponse } from "@/api/artworks";
import { ARTWORK_FILTER_FIELDS } from "@/lib/filter-fields";

import { galleryPathFor } from "../use-gallery-search";
import { RailGroup } from "./rail-group";

interface Props {
  artwork: ArtworkResponse;
}

/** An artwork's illustrators and tags, each linking to a gallery search for it. */
export function ArtworkTagList({ artwork }: Props) {
  return artwork.tags.map((group) => {
    const field = ARTWORK_FILTER_FIELDS.find((candidate) => candidate.key === group.field);
    if (!field || group.values.length === 0) return null;

    return (
      <RailGroup key={group.field} title={field.label} icon={field.icon}>
        {group.values.map((value) => (
          <li key={value.id} className="gallery-rail-row">
            <Link
              to={galleryPathFor(group.field, value)}
              className="gallery-rail-name"
              title={value.name}
            >
              {value.name}
            </Link>
            <span className="gallery-rail-count">{value.count.toLocaleString()}</span>
          </li>
        ))}
      </RailGroup>
    );
  });
}
