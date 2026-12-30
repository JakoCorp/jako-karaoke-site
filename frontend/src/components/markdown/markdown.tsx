import { Suspense, lazy } from "react";

import type { MarkdownProps } from "./markdown-content";

const MarkdownContent = lazy(async () => {
  const module = await import("./markdown-content");
  return { default: module.MarkdownContent };
});

/** Renders Markdown text. */
export function Markdown(props: MarkdownProps) {
  return (
    <Suspense fallback={null}>
      <MarkdownContent {...props} />
    </Suspense>
  );
}
