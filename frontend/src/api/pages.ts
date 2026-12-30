import { multipartSerializer } from "@/lib/multipart";

import { api } from "./client";
import type { components } from "./generated";

export type PageCategory = components["schemas"]["PageCategory"];
export type PageSummary = components["schemas"]["PageSummary"];
export type PageResponse = components["schemas"]["PageResponse"];

export const PAGE_CATEGORY_IDS = ["about"] as const satisfies readonly PageCategory[];

/** Page endpoints. */
export const pagesApi = {
  /** Returns the pages of a category in display order. */
  list: (category: PageCategory) => api.GET("/api/pages", { params: { query: { category } } }),

  /** Returns a page with its content and images. */
  get: (id: string) => api.GET("/api/pages/{id}", { params: { path: { id } } }),

  /** Creates an empty, unpublished page at the end of its category. */
  create: (body: components["schemas"]["CreatePageRequest"]) => api.POST("/api/pages", { body }),

  /** Replaces all fields of a page. */
  update: (id: string, body: components["schemas"]["UpdatePageRequest"]) =>
    api.PUT("/api/pages/{id}", { params: { path: { id } }, body }),

  /** Reorders the pages of a category. */
  reorder: (body: components["schemas"]["ReorderPagesRequest"]) =>
    api.PUT("/api/pages/order", { body }),

  /** Deletes a page and its images when nothing else uses them. */
  delete: (id: string) => api.DELETE("/api/pages/{id}", { params: { path: { id } } }),

  /** Uploads an image for use in the content of a page. */
  uploadImage: (id: string, file: File) =>
    api.POST("/api/pages/{id}/images", {
      params: { path: { id } },
      body: { file: "" } satisfies components["schemas"]["PageImageUpload"],
      bodySerializer: multipartSerializer({ file }),
    }),
};
