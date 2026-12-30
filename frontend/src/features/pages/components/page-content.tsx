import { Markdown } from "@/components/markdown/markdown";
import { usePage } from "@/hooks/api/pages";
import { formatDate } from "@/lib/format";

export function PageContent({ pageId }: { pageId: string }) {
  const { data: page, isLoading } = usePage(pageId);

  if (isLoading) return <div className="page-empty">Loading…</div>;
  if (!page) return <div className="page-empty">Could not load this page.</div>;
  if (page.content.trim() === "") return <div className="page-empty">Nothing here yet.</div>;

  return (
    <article className="pages-content">
      <Markdown content={page.content} images={page.images} cards />
      <p className="pages-updated">Last updated {formatDate(page.content_updated_at)}</p>
    </article>
  );
}
