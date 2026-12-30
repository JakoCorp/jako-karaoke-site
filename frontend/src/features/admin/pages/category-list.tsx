import { CaretDownIcon, CaretUpIcon } from "@phosphor-icons/react";

import type { PageCategory } from "@/api/pages";
import { PAGE_CATEGORIES } from "@/features/pages";
import { usePages, useReorderPages } from "@/hooks/api/pages";

interface CategoryListProps {
  category: PageCategory;
  selectedId: string | null;
  onSelect: (id: string) => void;
  onCreate: () => void;
}

/** Pages of one category in display order, with buttons to move them. */
export function CategoryList({ category, selectedId, onSelect, onCreate }: CategoryListProps) {
  const { data: pages, isLoading } = usePages(category);
  const reorderMutation = useReorderPages(category);
  const { label, path } = PAGE_CATEGORIES[category];

  function move(from: number, to: number) {
    if (!pages) return;
    const reordered = [...pages];
    reordered.splice(to, 0, ...reordered.splice(from, 1));
    reorderMutation.mutate(reordered);
  }

  return (
    <section className="admin-detail-section">
      <div className="admin-link-card-header">
        <h3 className="admin-panel-title">{label}</h3>
        <button type="button" className="btn btn-primary" onClick={onCreate}>
          New
        </button>
      </div>
      {isLoading && <p className="admin-empty">Loading…</p>}
      {!isLoading && !pages && <p className="admin-empty">Could not load pages.</p>}
      {pages?.length === 0 && <p className="admin-empty">No pages yet.</p>}
      <ul className="admin-page-list">
        {pages?.map((page, index) => (
          <li key={page.id} className="admin-page-row">
            <button
              type="button"
              className={
                page.id === selectedId
                  ? "admin-user-item admin-user-item--active"
                  : "admin-user-item"
              }
              onClick={() => {
                onSelect(page.id);
              }}
            >
              <div className="admin-item-title">{page.title}</div>
              <div className="admin-item-sub">
                {path}/{page.slug}
                {!page.is_published && " · Hidden"}
              </div>
            </button>
            <button
              type="button"
              className="admin-page-move"
              aria-label={`Move ${page.title} up`}
              disabled={index === 0 || reorderMutation.isPending}
              onClick={() => {
                move(index, index - 1);
              }}
            >
              <CaretUpIcon weight="bold" />
            </button>
            <button
              type="button"
              className="admin-page-move"
              aria-label={`Move ${page.title} down`}
              disabled={index === pages.length - 1 || reorderMutation.isPending}
              onClick={() => {
                move(index, index + 1);
              }}
            >
              <CaretDownIcon weight="bold" />
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
