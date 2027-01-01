import { multipartSerializer } from "@/lib/multipart";

import { api } from "./client";
import type { components } from "./generated";

export type LoadingScreen = components["schemas"]["AssetInfo"];

/** Loading screen endpoints. */
export const loadingScreensApi = {
  /** Returns all loading screens, oldest first. */
  list: () => api.GET("/api/loading-screens", {}),

  /** Uploads an image as a loading screen. */
  upload: (file: File) =>
    api.POST("/api/loading-screens", {
      body: { file: "" } satisfies components["schemas"]["LoadingScreenUpload"],
      bodySerializer: multipartSerializer({ file }),
    }),

  /** Deletes a loading screen by asset ID. */
  delete: (assetId: string) =>
    api.DELETE("/api/loading-screens/{asset_id}", { params: { path: { asset_id: assetId } } }),
};
