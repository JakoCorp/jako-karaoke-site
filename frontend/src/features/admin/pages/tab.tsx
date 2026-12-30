import { useState } from "react";

import { PAGE_CATEGORY_IDS, type PageCategory } from "@/api/pages";

import { useConfirmLeave } from "../unsaved-changes/context";
import { CategoryList } from "./category-list";
import { CreatePagePanel } from "./create-panel";
import { PageDetailPanel } from "./detail";

type Selection = { type: "page"; id: string } | { type: "new"; category: PageCategory };

export function PagesAdminTab() {
  const confirmLeave = useConfirmLeave();
  const [selection, setSelection] = useState<Selection | null>(null);
  const selectedId = selection?.type === "page" ? selection.id : null;

  return (
    <div className="admin-layout">
      <div className="admin-panel">
        <div className="admin-panel-scroll">
          {PAGE_CATEGORY_IDS.map((category) => (
            <CategoryList
              key={category}
              category={category}
              selectedId={selectedId}
              onSelect={(id) => {
                if (id === selectedId) return;
                confirmLeave(() => {
                  setSelection({ type: "page", id });
                });
              }}
              onCreate={() => {
                confirmLeave(() => {
                  setSelection({ type: "new", category });
                });
              }}
            />
          ))}
        </div>
      </div>

      <div className="admin-panel">
        {selection === null && <p className="admin-empty">Select a page to edit it.</p>}
        {selection?.type === "new" && (
          <CreatePagePanel
            key={selection.category}
            category={selection.category}
            onClose={() => setSelection(null)}
            onCreated={(id) => setSelection({ type: "page", id })}
          />
        )}
        {selection?.type === "page" && (
          <PageDetailPanel
            key={selection.id}
            pageId={selection.id}
            onClose={() => setSelection(null)}
          />
        )}
      </div>
    </div>
  );
}
