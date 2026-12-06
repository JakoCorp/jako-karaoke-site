import type { ArtworkResponse } from "@/api/artworks";
import { ClampedText } from "@/components/clamped-text";
import { resolveAssetUrl } from "@/lib/asset-url";
import { getVideoEmbedInfo } from "@/lib/video-embed";

import { aspectRatio } from "../lib/masonry";
import { ArtworkInfo } from "./artwork-info";
import { ArtworkTagList } from "./artwork-tag-list";

interface Props {
  artwork: ArtworkResponse;
}

/** The image, the playable video, or the embedded player of an artwork. */
function ArtworkMediaView({ artwork, title }: Props & { title: string }) {
  const originalUrl = resolveAssetUrl(artwork.original);
  const sampleUrl = resolveAssetUrl(artwork.sample);

  if (artwork.media === "external") {
    const embedUrl = originalUrl ? getVideoEmbedInfo(originalUrl).embedUrl : null;
    if (!embedUrl) return null;
    return (
      <iframe
        src={embedUrl}
        title={title}
        className="gallery-detail-embed"
        style={{ aspectRatio: aspectRatio(artwork) }}
        allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
        allowFullScreen
        // oxlint-disable-next-line react/iframe-missing-sandbox
        sandbox="allow-scripts allow-same-origin allow-presentation allow-popups allow-forms"
      />
    );
  }
  if (artwork.media === "video") {
    return (
      <video
        src={originalUrl}
        poster={sampleUrl ?? artwork.thumbnail_url ?? undefined}
        controls
        loop
        playsInline
        className="gallery-detail-media"
      >
        <track kind="captions" />
      </video>
    );
  }
  const image = <img src={sampleUrl ?? originalUrl} alt={title} className="gallery-detail-media" />;
  if (!sampleUrl || !originalUrl) return image;
  return (
    <a href={originalUrl} target="_blank" rel="noreferrer" className="block">
      {image}
    </a>
  );
}

export function ArtworkDetailView({ artwork }: Props) {
  const title = artwork.title ?? "Untitled artwork";

  return (
    <>
      <aside className="gallery-rail" aria-label="Artwork details">
        <ArtworkTagList artwork={artwork} />
        <ArtworkInfo artwork={artwork} />
      </aside>

      <div className="gallery-main">
        <h1 className="mb-3 text-center gallery-detail-title">{title}</h1>
        <ArtworkMediaView artwork={artwork} title={title} />
        {artwork.description && (
          <ClampedText key={artwork.id} text={artwork.description} className="mt-3" />
        )}
      </div>
    </>
  );
}
