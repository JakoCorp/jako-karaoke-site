import { multipartSerializer } from "@/lib/multipart";

import { api } from "./client";
import type { components } from "./generated";
import type { QueryOf } from "./types";

export type ArtworkSummary = components["schemas"]["ArtworkSummary"];
export type ArtworkResponse = components["schemas"]["ArtworkResponse"];
export type ArtworkMedia = components["schemas"]["ArtworkMedia"];
export type ArtworkTagKind = components["schemas"]["ArtworkTagKind"];
export type ArtworkSortField = components["schemas"]["ArtworkSort"];
export type ArtworkTagGroup = components["schemas"]["ArtworkTagGroup"];

/** Query parameters of the artworks list endpoint. */
export type ArtworkListParams = QueryOf<"list_artworks">;

export const ARTWORK_TAG_KINDS = [
  "character",
  "general",
  "meta",
] as const satisfies readonly ArtworkTagKind[];

export const ARTWORK_MEDIA_LABELS: Record<ArtworkMedia, string> = {
  image: "Image",
  video: "Video",
  external: "Link",
};

/** Artwork endpoints. */
export const artworksApi = {
  /** Returns a paginated list of artworks with the illustrators and tags of the page. */
  list: (params?: ArtworkListParams) => api.GET("/api/artworks", { params: { query: params } }),

  /** Returns a single artwork by ID. */
  get: (id: string) => api.GET("/api/artworks/{id}", { params: { path: { id } } }),

  /** Uploads an image or video and creates its artwork. Everything else is set with `update`. */
  upload: (file: File) =>
    api.POST("/api/artworks", {
      body: { file: "" } satisfies components["schemas"]["ArtworkUploadForm"],
      bodySerializer: multipartSerializer({ file }),
    }),

  /** Creates an artwork for a YouTube video. Everything else is set with `update`. */
  link: (externalUrl: string) =>
    api.POST("/api/artworks/link", {
      body: { external_url: externalUrl } satisfies components["schemas"]["LinkArtworkRequest"],
    }),

  /** Replaces the title, description, source link, illustrators and tags of an artwork. */
  update: (id: string, body: components["schemas"]["UpdateArtworkRequest"]) =>
    api.PUT("/api/artworks/{id}", { params: { path: { id } }, body }),

  /** Deletes an artwork and its files when nothing else uses them. */
  delete: (id: string) => api.DELETE("/api/artworks/{id}", { params: { path: { id } } }),
};
