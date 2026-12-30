import { EyeSlashIcon } from "@phosphor-icons/react";
import { Link } from "react-router";

import type { PageCategory } from "@/api/pages";
import { usePages } from "@/hooks/api/pages";

import { PAGE_CATEGORIES } from "../categories";
import { PageContent } from "./page-content";

interface CategoryPagesProps {
  category: PageCategory;
  /** Page to show. Defaults to the first one. */
  slug?: string;
}

/** Shows one page of a category, with tabs to switch between them. */
export function CategoryPages({ category, slug }: CategoryPagesProps) {
  const { data: pages, isLoading } = usePages(category);
  const { label, path } = PAGE_CATEGORIES[category];

  if (isLoading) return <div className="page-empty">Loading…</div>;
  if (!pages) return <div className="page-empty">Could not load this page.</div>;

  const selected = slug === undefined ? pages[0] : pages.find((page) => page.slug === slug);

  return (
    <>
      {(pages.length > 1 || (pages.length === 1 && !selected)) && (
        <nav className="pages-tabs" aria-label={`${label} pages`}>
          {pages.map((page) => (
            <Link
              key={page.id}
              to={`${path}/${page.slug}`}
              className="pages-tab"
              aria-current={page.id === selected?.id ? "page" : undefined}
            >
              {page.title}
              {!page.is_published && <EyeSlashIcon size={16} aria-label="Hidden" />}
            </Link>
          ))}
        </nav>
      )}
      {selected ? (
        <PageContent key={selected.id} pageId={selected.id} />
      ) : (
        <div className="page-empty">
          {slug === undefined ? "Nothing here yet." : "Page not found."}
        </div>
      )}
    </>
  );
}
