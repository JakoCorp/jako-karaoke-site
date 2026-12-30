import type { PageCategory } from "@/api/pages";

/** Label and path of each page category. */
export const PAGE_CATEGORIES: Record<PageCategory, { label: string; path: string }> = {
  about: { label: "About", path: "/about" },
};
