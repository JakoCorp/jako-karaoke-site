import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Link } from "react-router";

import { ensureOk, unwrap } from "@/api/client";
import { pagesApi, type PageResponse } from "@/api/pages";
import { ConfirmDialog } from "@/components/confirm-dialog";
import { PAGE_CATEGORIES } from "@/features/pages";
import { pageKeys, usePage } from "@/hooks/api/pages";
import { failureMessage } from "@/lib/error-message";
import { isValidSlug } from "@/lib/slug";

import { MarkdownEditor } from "../components/markdown-editor";
import { useReportUnsavedChanges } from "../unsaved-changes/context";
import { TitleFields } from "./title-fields";

const MAX_CONTENT_LENGTH = 100_000;

function PageForm({ page, onClose }: { page: PageResponse; onClose: () => void }) {
  const queryClient = useQueryClient();
  const [saved, setSaved] = useState(page);
  const [title, setTitle] = useState(page.title);
  const [slug, setSlug] = useState(page.slug);
  const [content, setContent] = useState(page.content);
  const [isPublished, setIsPublished] = useState(page.is_published);
  const [images, setImages] = useState(page.images);
  const [isUploading, setIsUploading] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);

  const { path } = PAGE_CATEGORIES[page.category];
  const hasChanges =
    title.trim() !== saved.title ||
    slug !== saved.slug ||
    content !== saved.content ||
    isPublished !== saved.is_published;
  useReportUnsavedChanges(hasChanges);

  const updateMutation = useMutation({
    mutationFn: async () =>
      unwrap(
        await pagesApi.update(page.id, {
          title: title.trim(),
          slug,
          content,
          is_published: isPublished,
        }),
      ),
    onSuccess: (updated) => {
      setSaved(updated);
      setImages(updated.images);
      queryClient.setQueryData(pageKeys.detail(page.id), updated);
      void queryClient.invalidateQueries({ queryKey: pageKeys.list(page.category) });
    },
  });

  const deleteMutation = useMutation({
    mutationFn: async () => {
      ensureOk(await pagesApi.delete(page.id));
    },
    onSuccess: () => {
      onClose();
      void queryClient.invalidateQueries({ queryKey: pageKeys.list(page.category) });
    },
  });

  async function uploadImage(file: File) {
    setIsUploading(true);
    const result = await pagesApi.uploadImage(page.id, file).finally(() => {
      setIsUploading(false);
    });
    const image = unwrap(result);
    setImages((current) => [...current, image]);
    return image;
  }

  const canSave =
    hasChanges &&
    !updateMutation.isPending &&
    !isUploading &&
    title.trim() !== "" &&
    isValidSlug(slug);

  return (
    <>
      <div className="admin-link-card-header">
        <h3 className="admin-panel-title">{saved.title}</h3>
        <div className="admin-tag-confirm">
          <Link className="btn btn-secondary" to={`${path}/${saved.slug}`}>
            View
          </Link>
          <button
            type="button"
            className="btn btn-secondary"
            onClick={() => {
              setDeleteOpen(true);
            }}
          >
            Delete
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={!canSave}
            onClick={() => {
              updateMutation.mutate();
            }}
          >
            {updateMutation.isPending ? "Saving…" : "Save"}
          </button>
        </div>
      </div>

      <div className="admin-panel-scroll">
        {updateMutation.isError && (
          <p className="form-error">
            {failureMessage("Failed to save page", updateMutation.error)}
          </p>
        )}
        <TitleFields
          title={title}
          slug={slug}
          basePath={path}
          onTitleChange={setTitle}
          onSlugChange={setSlug}
        />
        {slug !== saved.slug && (
          <p className="form-hint">Links to the old address will stop working.</p>
        )}
        <label className="form-checkbox">
          <input
            type="checkbox"
            checked={isPublished}
            onChange={(event) => {
              setIsPublished(event.target.checked);
            }}
          />
          Published
        </label>
        <MarkdownEditor
          label="Content"
          value={content}
          maxLength={MAX_CONTENT_LENGTH}
          images={images}
          canUpload={!isUploading && !updateMutation.isPending}
          onChange={setContent}
          onUploadImage={uploadImage}
        />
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
        description={`"${saved.title}" will be deleted.`}
        variant="danger"
        isPending={deleteMutation.isPending}
        error={
          deleteMutation.isError
            ? failureMessage("Failed to delete page", deleteMutation.error)
            : null
        }
      />
    </>
  );
}

export function PageDetailPanel({ pageId, onClose }: { pageId: string; onClose: () => void }) {
  const { data: page, isLoading } = usePage(pageId);

  if (isLoading) return <p className="admin-empty">Loading…</p>;
  if (!page) return <p className="admin-empty">Could not load this page.</p>;
  return <PageForm page={page} onClose={onClose} />;
}
