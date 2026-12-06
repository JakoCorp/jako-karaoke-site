import { TrashIcon } from "@phosphor-icons/react";
import { useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { artworksApi } from "@/api/artworks";
import { unwrap } from "@/api/client";
import { artworkKeys } from "@/hooks/api/artworks";
import { errorMessage } from "@/lib/error-message";

type UploadStatus =
  | { state: "waiting" }
  | { state: "uploading" }
  | { state: "done"; artworkId: string }
  | { state: "failed"; message: string };

interface UploadItem {
  /** A file to upload or a YouTube link to add. */
  source: File | string;
  status: UploadStatus;
}

const STATUS_LABELS = { waiting: "Waiting", uploading: "Uploading…", done: "Uploaded" } as const;

function statusText(status: UploadStatus): string {
  return status.state === "failed" ? status.message : STATUS_LABELS[status.state];
}

function sourceName(source: File | string): string {
  return typeof source === "string" ? source : source.name;
}

async function send(source: File | string) {
  return unwrap(
    typeof source === "string" ? await artworksApi.link(source) : await artworksApi.upload(source),
  );
}

export function ArtworkUploadPanel({
  onClose,
  onOpen,
}: {
  onClose: () => void;
  /** Called with the ID of an uploaded artwork the user chose to edit. */
  onOpen: (artworkId: string) => void;
}) {
  const [items, setItems] = useState<UploadItem[]>([]);
  const [isUploading, setIsUploading] = useState(false);
  const [linkUrl, setLinkUrl] = useState("");
  const fileInputRef = useRef<HTMLInputElement>(null);
  const queryClient = useQueryClient();

  const pendingCount = items.filter((item) => item.status.state !== "done").length;

  function addSources(sources: (File | string)[]) {
    setItems((previous) => [
      ...previous,
      ...sources.map((source) => ({ source, status: { state: "waiting" } as const })),
    ]);
  }

  function setStatus(index: number, status: UploadStatus) {
    setItems((previous) => previous.map((item, i) => (i === index ? { ...item, status } : item)));
  }

  async function uploadAll() {
    setIsUploading(true);
    for (const [index, item] of items.entries()) {
      if (item.status.state === "done") continue;
      setStatus(index, { state: "uploading" });
      try {
        const artwork = await send(item.source);
        setStatus(index, { state: "done", artworkId: artwork.id });
      } catch (error) {
        setStatus(index, { state: "failed", message: errorMessage(error, "Upload failed.") });
      }
    }
    setIsUploading(false);
    await queryClient.invalidateQueries({ queryKey: artworkKeys.all() });
  }

  return (
    <>
      <div className="admin-panel-header">
        <h3 className="admin-panel-title">Upload artwork</h3>
        <div className="admin-tag-confirm">
          <button
            className="btn btn-secondary"
            type="button"
            disabled={isUploading}
            onClick={onClose}
          >
            Close
          </button>
          <button
            className="btn btn-primary"
            type="button"
            disabled={isUploading || pendingCount === 0}
            onClick={() => {
              void uploadAll();
            }}
          >
            {isUploading ? "Uploading…" : `Upload ${String(pendingCount)}`}
          </button>
        </div>
      </div>
      <div className="admin-panel-scroll">
        <div className="form-field">
          <button
            type="button"
            className="btn btn-secondary"
            disabled={isUploading}
            onClick={() => {
              fileInputRef.current?.click();
            }}
          >
            Choose files
          </button>
          <input
            ref={fileInputRef}
            type="file"
            multiple
            accept="image/jpeg,image/png,image/gif,image/webp,video/mp4,video/webm"
            className="sr-only"
            onChange={(event) => {
              addSources(Array.from(event.target.files ?? []));
              event.target.value = "";
            }}
          />
          <div className="admin-link-input-row">
            <input
              type="url"
              className="form-input"
              placeholder="https://www.youtube.com/watch?v=…"
              value={linkUrl}
              onChange={(event) => {
                setLinkUrl(event.target.value);
              }}
            />
            <button
              type="button"
              className="btn btn-secondary"
              disabled={isUploading || linkUrl.trim() === ""}
              onClick={() => {
                addSources([linkUrl.trim()]);
                setLinkUrl("");
              }}
            >
              Add link
            </button>
          </div>
        </div>
        {items.map((item, index) => {
          const uploadedId = item.status.state === "done" ? item.status.artworkId : null;
          const name = sourceName(item.source);
          return (
            <div key={`${name}-${String(index)}`} className="admin-audio-item">
              <span className="admin-asset-info">
                <span className="admin-link-url">{name}</span>
                <span className={item.status.state === "failed" ? "form-error" : "admin-item-sub"}>
                  {statusText(item.status)}
                </span>
              </span>
              {uploadedId !== null ? (
                <button
                  type="button"
                  className="btn btn-secondary"
                  disabled={isUploading}
                  onClick={() => {
                    onOpen(uploadedId);
                  }}
                >
                  Edit
                </button>
              ) : (
                <button
                  type="button"
                  className="btn btn-secondary"
                  disabled={isUploading}
                  aria-label={`Remove ${name}`}
                  onClick={() => {
                    setItems((previous) => previous.filter((_, i) => i !== index));
                  }}
                >
                  <TrashIcon weight="bold" />
                </button>
              )}
            </div>
          );
        })}
        {items.length === 0 && (
          <p className="admin-empty">
            Choose images or videos, or add YouTube links. Tags and illustrators are set after the
            upload.
          </p>
        )}
      </div>
    </>
  );
}
