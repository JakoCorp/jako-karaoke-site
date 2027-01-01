import { useRef, useState } from "react";

import { ConfirmDialog } from "@/components/confirm-dialog";
import {
  useDeleteLoadingScreen,
  useLoadingScreens,
  useUploadLoadingScreens,
} from "@/hooks/api/loading-screens";
import { resolveAssetUrl } from "@/lib/asset-url";
import { failureMessage } from "@/lib/error-message";

import { assetLabel } from "../components/asset-utils";

export function LoadingScreensAdminTab() {
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  const { data: loadingScreens = [], isLoading, isError, error } = useLoadingScreens();
  const upload = useUploadLoadingScreens();
  const remove = useDeleteLoadingScreen();

  return (
    <div className="admin-loading-screens">
      <div className="admin-panel-header">
        <h2 className="flex-1 admin-panel-title">Loading screens</h2>
        <button
          type="button"
          className="btn btn-primary"
          disabled={upload.isPending}
          onClick={() => fileInputRef.current?.click()}
        >
          {upload.isPending ? "Uploading…" : "Upload"}
        </button>
        <input
          ref={fileInputRef}
          type="file"
          multiple
          accept="image/gif,image/webp"
          className="sr-only"
          aria-label="Loading screen files"
          onChange={(event) => {
            const files = Array.from(event.target.files ?? []);
            event.target.value = "";
            if (files.length > 0) upload.mutate(files);
          }}
        />
      </div>

      {upload.isError && (
        <p className="form-error">
          {failureMessage("Failed to upload loading screen", upload.error)}
        </p>
      )}
      {isError && (
        <p className="form-error">{failureMessage("Failed to load loading screens", error)}</p>
      )}
      {isLoading && <p className="admin-empty">Loading…</p>}
      {!isLoading && !isError && loadingScreens.length === 0 && (
        <p className="admin-empty">No loading screens yet.</p>
      )}

      <ul className="admin-loading-screen-grid">
        {loadingScreens.map((loadingScreen) => (
          <li key={loadingScreen.asset_id} className="admin-loading-screen-item">
            <img src={resolveAssetUrl(loadingScreen)} alt="" loading="lazy" />
            <span className="truncate text-sm">{assetLabel(loadingScreen)}</span>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={() => {
                setConfirmDeleteId(loadingScreen.asset_id);
              }}
            >
              Delete
            </button>
          </li>
        ))}
      </ul>

      <ConfirmDialog
        open={confirmDeleteId !== null}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) {
            setConfirmDeleteId(null);
            remove.reset();
          }
        }}
        onConfirm={() => {
          if (confirmDeleteId === null) return;
          remove.mutate(confirmDeleteId, {
            onSuccess: () => {
              setConfirmDeleteId(null);
            },
          });
        }}
        variant="danger"
        isPending={remove.isPending}
        error={
          remove.isError ? failureMessage("Failed to delete loading screen", remove.error) : null
        }
      />
    </div>
  );
}
