import type { ReactNode } from "react";
import ReactMarkdown, { defaultUrlTransform, type Components } from "react-markdown";
import { Link } from "react-router";
import remarkGfm from "remark-gfm";

import type { AssetInfo } from "@/api/types";
import { resolveAssetUrl } from "@/lib/asset-url";

import { Callout } from "./callout";
import { remarkCallouts } from "./remark-callouts";
import { remarkCards } from "./remark-cards";

const ASSET_SCHEME = "asset:";

const PLUGINS = [remarkGfm, remarkCallouts];
const PLUGINS_WITH_CARDS = [...PLUGINS, remarkCards];

function MarkdownLink({ href = "", children }: { href?: string; children?: ReactNode }) {
  if (href.startsWith("/") && !href.startsWith("//")) return <Link to={href}>{children}</Link>;
  if (!/^(?:https?:)?\/\//i.test(href)) return <a href={href}>{children}</a>;
  return (
    <a href={href} target="_blank" rel="noreferrer">
      {children}
    </a>
  );
}

function MarkdownImage({ src, alt = "", title }: { src?: string; alt?: string; title?: string }) {
  if (!src) return <span className="markdown-missing-image">Missing image {alt}</span>;
  return <img src={src} alt={alt} title={title} loading="lazy" />;
}

function MarkdownTable({ children }: { children?: ReactNode }) {
  return (
    <div className="markdown-table">
      <table>{children}</table>
    </div>
  );
}

const COMPONENTS: Components = {
  h1: "h2",
  h2: "h3",
  h3: "h4",
  h4: "h5",
  h5: "h6",
  a: MarkdownLink,
  aside: Callout,
  img: MarkdownImage,
  table: MarkdownTable,
};

export interface MarkdownProps {
  content: string;
  /** Images available as `asset:<id>`. */
  images?: readonly AssetInfo[];
  /** Splits the content into cards at each `#` heading. */
  cards?: boolean;
}

export function MarkdownContent({ content, images = [], cards = false }: MarkdownProps) {
  function transformUrl(url: string): string {
    if (!url.startsWith(ASSET_SCHEME)) return defaultUrlTransform(url);
    const id = url.slice(ASSET_SCHEME.length).toLowerCase();
    return resolveAssetUrl(images.find((image) => image.asset_id === id)) ?? "";
  }

  return (
    <div className="markdown">
      <ReactMarkdown
        remarkPlugins={cards ? PLUGINS_WITH_CARDS : PLUGINS}
        components={COMPONENTS}
        urlTransform={transformUrl}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}
