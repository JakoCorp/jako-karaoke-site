import { PlayIcon } from "@phosphor-icons/react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { ArtistInfo } from "@/api/artists";
import {
  ARTWORK_MEDIA_LABELS,
  ARTWORK_TAG_KINDS,
  artworksApi,
  type ArtworkTagGroup,
  type ArtworkTagKind,
} from "@/api/artworks";
import { ensureOk, unwrap } from "@/api/client";
import { tagsApi } from "@/api/tags";
import { ClampedText } from "@/components/clamped-text";
import { ConfirmDialog } from "@/components/confirm-dialog";
import { artworkKeys, useArtwork } from "@/hooks/api/artworks";
import { filterCatalogKeys } from "@/hooks/api/filter-catalog";
import { tagKeys, useTags } from "@/hooks/api/tags";
import { resolveAssetUrl } from "@/lib/asset-url";
import { failureMessage } from "@/lib/error-message";

import { ArtistPicker } from "../components/entity-pickers";
import { ExpandingTextarea } from "../components/expanding-textarea";
import { TagPicker, type TagAssignment } from "../components/pickers";
import { resolveTagAssignments } from "../components/tag-utils";

const MAX_TITLE_LENGTH = 256;

/** Splits an artwork's tag groups into illustrators and tags. */
function splitTags(groups: readonly ArtworkTagGroup[]) {
  const illustrators = groups.find((group) => group.field === "illustrator")?.values ?? [];
  const tags = groups.flatMap((group) => {
    const kind = ARTWORK_TAG_KINDS.find((candidate) => candidate === group.field);
    return kind ? group.values.map((value) => ({ ...value, kind })) : [];
  });
  return { illustrators, tags };
}

export function ArtworkDetailPanel({
  artworkId,
  onClose,
}: {
  artworkId: string;
  onClose: () => void;
}) {
  const [isEditing, setIsEditing] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [editTitle, setEditTitle] = useState("");
  const [editDescription, setEditDescription] = useState("");
  const [editSourceUrl, setEditSourceUrl] = useState("");
  const [editArtists, setEditArtists] = useState<ArtistInfo[]>([]);
  const [editTags, setEditTags] = useState<TagAssignment<ArtworkTagKind>[]>([]);
  const [formError, setFormError] = useState<string | null>(null);

  const queryClient = useQueryClient();
  const { data: artwork } = useArtwork(artworkId);
  const { data: allTags } = useTags(isEditing);

  const updateMutation = useMutation({
    mutationFn: async () => {
      const resolvedTags = await resolveTagAssignments(
        editTags,
        async (name) => unwrap(await tagsApi.create({ name })).id,
      );
      unwrap(
        await artworksApi.update(artworkId, {
          title: editTitle,
          description: editDescription,
          source_url: editSourceUrl,
          artist_ids: editArtists.map((artist) => artist.id),
          tags: resolvedTags,
        }),
      );
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: artworkKeys.all() });
      void queryClient.invalidateQueries({ queryKey: tagKeys.all() });
      void queryClient.invalidateQueries({ queryKey: filterCatalogKeys.all() });
      setIsEditing(false);
      setFormError(null);
    },
    onError: (error) => {
      setFormError(failureMessage("Failed to update artwork", error));
    },
  });

  const deleteMutation = useMutation({
    mutationFn: async () => {
      ensureOk(await artworksApi.delete(artworkId));
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: artworkKeys.all() });
      void queryClient.invalidateQueries({ queryKey: filterCatalogKeys.all() });
      onClose();
    },
  });

  function startEditing() {
    if (!artwork) return;
    setEditTitle(artwork.title ?? "");
    setEditDescription(artwork.description ?? "");
    setEditSourceUrl(artwork.original.source_url ?? "");
    const { illustrators, tags } = splitTags(artwork.tags);
    setEditArtists(illustrators);
    setEditTags(tags.map((tag) => ({ type: "existing" as const, tagId: tag.id, kind: tag.kind })));
    setFormError(null);
    setIsEditing(true);
  }

  function cancelEditing() {
    setIsEditing(false);
    setFormError(null);
  }

  function addExistingTag(tagId: string) {
    setEditTags((previous) => [...previous, { type: "existing", tagId, kind: "general" }]);
  }

  function addPendingTag(name: string) {
    setEditTags((previous) => [
      ...previous,
      { type: "pending", pendingName: name, kind: "general" },
    ]);
  }

  function removeTag(key: string) {
    setEditTags((previous) =>
      previous.filter((a) => (a.type === "existing" ? a.tagId !== key : a.pendingName !== key)),
    );
  }

  function changeTagKind(key: string, kind: ArtworkTagKind) {
    setEditTags((previous) =>
      previous.map((a) => {
        if (a.type === "existing" && a.tagId === key) return { ...a, kind };
        if (a.type === "pending" && a.pendingName === key) return { ...a, kind };
        return a;
      }),
    );
  }

  if (!artwork) return <p className="admin-empty">Loading…</p>;

  const heading = artwork.title ?? "Untitled artwork";
  const { illustrators, tags } = splitTags(artwork.tags);

  if (isEditing) {
    return (
      <>
        <div className="admin-panel-header">
          <h3 className="admin-panel-title">{heading}</h3>
          <div className="admin-tag-confirm">
            <button className="btn btn-secondary" type="button" onClick={cancelEditing}>
              Cancel
            </button>
            <button
              className="btn btn-primary"
              type="button"
              disabled={updateMutation.isPending}
              onClick={() => {
                updateMutation.mutate();
              }}
            >
              {updateMutation.isPending ? "Saving…" : "Save"}
            </button>
          </div>
        </div>
        <div className="admin-panel-scroll">
          <div className="form-field">
            <label className="form-label" htmlFor="artwork-edit-title">
              Title
            </label>
            <input
              id="artwork-edit-title"
              className="form-input"
              type="text"
              maxLength={MAX_TITLE_LENGTH}
              value={editTitle}
              onChange={(event) => {
                setEditTitle(event.target.value);
              }}
            />
          </div>
          <div className="form-field">
            <label className="form-label" htmlFor="artwork-edit-description">
              Description
            </label>
            <ExpandingTextarea
              id="artwork-edit-description"
              className="form-input"
              value={editDescription}
              onChange={(event) => {
                setEditDescription(event.target.value);
              }}
            />
          </div>
          <div className="form-field">
            <label className="form-label" htmlFor="artwork-edit-source">
              Source link
            </label>
            <input
              id="artwork-edit-source"
              className="form-input"
              type="url"
              placeholder="https://"
              value={editSourceUrl}
              onChange={(event) => {
                setEditSourceUrl(event.target.value);
              }}
            />
          </div>
          <ArtistPicker label="Illustrators" selected={editArtists} onChange={setEditArtists} />
          <TagPicker
            allTags={allTags ?? []}
            selected={editTags}
            kinds={ARTWORK_TAG_KINDS}
            onAddExisting={addExistingTag}
            onAddPending={addPendingTag}
            onRemove={removeTag}
            onKindChange={changeTagKind}
          />
          {formError !== null && <p className="form-error">{formError}</p>}
        </div>
      </>
    );
  }

  const originalUrl = resolveAssetUrl(artwork.original);
  const size =
    artwork.media === "image" && artwork.width && artwork.height
      ? `${String(artwork.width)} × ${String(artwork.height)}`
      : null;

  return (
    <>
      <div className="admin-panel-header">
        <h3 className="admin-panel-title">{heading}</h3>
        <div className="admin-tag-confirm">
          <button className="btn btn-secondary" onClick={startEditing}>
            Edit
          </button>
          <button
            className="btn btn-secondary"
            onClick={() => {
              setDeleteOpen(true);
            }}
          >
            Delete
          </button>
        </div>
      </div>
      <ConfirmDialog
        open={deleteOpen}
        onOpenChange={(nextOpen) => {
          setDeleteOpen(nextOpen);
          if (!nextOpen) deleteMutation.reset();
        }}
        onConfirm={() => {
          deleteMutation.mutate();
        }}
        variant="danger"
        isPending={deleteMutation.isPending}
        error={
          deleteMutation.isError
            ? failureMessage("Failed to delete artwork", deleteMutation.error)
            : null
        }
      />

      <div className="admin-panel-scroll">
        <a href={originalUrl} target="_blank" rel="noreferrer" className="admin-artwork-preview">
          {artwork.thumbnail_url ? (
            <img src={artwork.thumbnail_url} alt={heading} />
          ) : (
            <span className="avatar-placeholder size-40 rounded-lg">
              <PlayIcon size={32} weight="fill" aria-hidden="true" />
              <span className="sr-only">{heading}</span>
            </span>
          )}
        </a>
        <div className="admin-detail-section">
          <span className="admin-detail-label">Type</span>
          <span className="admin-empty">{ARTWORK_MEDIA_LABELS[artwork.media]}</span>
        </div>
        {size && (
          <div className="admin-detail-section">
            <span className="admin-detail-label">Size</span>
            <span className="admin-empty">{size}</span>
          </div>
        )}
        <div className="admin-detail-section">
          <span className="admin-detail-label">Favorites</span>
          <span className="admin-empty">{artwork.favorite_count.toLocaleString()}</span>
        </div>
        {artwork.original.source_url && (
          <div className="admin-detail-section">
            <span className="admin-detail-label">Source</span>
            <a
              href={artwork.original.source_url}
              target="_blank"
              rel="noreferrer noopener"
              className="admin-link-url"
            >
              {artwork.original.source_url}
            </a>
          </div>
        )}
        {artwork.description && (
          <div className="admin-detail-section">
            <span className="admin-detail-label">Description</span>
            <ClampedText key={artwork.id} text={artwork.description} />
          </div>
        )}
        {illustrators.length > 0 && (
          <div className="admin-detail-section">
            <span className="admin-detail-label">Illustrators</span>
            <div className="admin-pills">
              {illustrators.map((artist) => (
                <span key={artist.id} className="admin-pill-display">
                  {artist.name}
                </span>
              ))}
            </div>
          </div>
        )}
        {tags.length > 0 && (
          <div className="admin-detail-section">
            <span className="admin-detail-label">Tags</span>
            <div className="admin-pills">
              {tags.map((tag) => (
                <span key={tag.id} className="admin-pill-display">
                  {tag.name}
                  <span className="admin-pill-kind">{tag.kind}</span>
                </span>
              ))}
            </div>
          </div>
        )}
      </div>
    </>
  );
}
