import { useParams } from "react-router";

import { useArtwork } from "@/hooks/api/artworks";

import { ArtworkDetailView } from "../components/detail-view";

export function ArtworkDetailPage() {
  const { id } = useParams<{ id: string }>();
  const { data: artwork, isLoading } = useArtwork(id!);

  if (isLoading) return <div className="perf-detail-empty gallery-main">Loading…</div>;
  if (!artwork) return <div className="perf-detail-empty gallery-main">Artwork not found.</div>;

  return <ArtworkDetailView artwork={artwork} />;
}
