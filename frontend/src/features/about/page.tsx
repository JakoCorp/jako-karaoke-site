import { useParams } from "react-router";

import { CategoryPages } from "@/features/pages";

export function AboutPage() {
  const { slug } = useParams<{ slug: string }>();

  return (
    <div className="pages-column">
      <div className="page-header">
        <h1 className="page-title">About</h1>
      </div>
      <CategoryPages category="about" slug={slug} />
    </div>
  );
}
