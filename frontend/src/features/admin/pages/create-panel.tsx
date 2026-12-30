import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { unwrap } from "@/api/client";
import { pagesApi, type PageCategory } from "@/api/pages";
import { PAGE_CATEGORIES } from "@/features/pages";
import { pageKeys } from "@/hooks/api/pages";
import { failureMessage } from "@/lib/error-message";
import { isValidSlug, slugify } from "@/lib/slug";

import { TitleFields } from "./title-fields";

interface CreatePagePanelProps {
  category: PageCategory;
  onClose: () => void;
  onCreated: (id: string) => void;
}

export function CreatePagePanel({ category, onClose, onCreated }: CreatePagePanelProps) {
  const queryClient = useQueryClient();
  const [title, setTitle] = useState("");
  const [customSlug, setCustomSlug] = useState<string | null>(null);
  const slug = customSlug ?? slugify(title);

  const createMutation = useMutation({
    mutationFn: async () => unwrap(await pagesApi.create({ category, title: title.trim(), slug })),
    onSuccess: (page) => {
      queryClient.setQueryData(pageKeys.detail(page.id), page);
      void queryClient.invalidateQueries({ queryKey: pageKeys.list(category) });
      onCreated(page.id);
    },
  });

  return (
    <form
      className="admin-panel-scroll"
      onSubmit={(event) => {
        event.preventDefault();
        createMutation.mutate();
      }}
    >
      <div className="admin-link-card-header">
        <h3 className="admin-panel-title">New page</h3>
        <div className="admin-tag-confirm">
          <button type="button" className="btn btn-secondary" onClick={onClose}>
            Cancel
          </button>
          <button
            type="submit"
            className="btn btn-primary"
            disabled={createMutation.isPending || title.trim() === "" || !isValidSlug(slug)}
          >
            {createMutation.isPending ? "Creating…" : "Create"}
          </button>
        </div>
      </div>
      <TitleFields
        title={title}
        slug={slug}
        basePath={PAGE_CATEGORIES[category].path}
        onTitleChange={setTitle}
        onSlugChange={setCustomSlug}
      />
      <p className="form-hint">This page is hidden until you publish it.</p>
      {createMutation.isError && (
        <p className="form-error">
          {failureMessage("Failed to create page", createMutation.error)}
        </p>
      )}
    </form>
  );
}
