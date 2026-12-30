import { useState, type ReactNode } from "react";
import { useBeforeUnload, useBlocker } from "react-router";

import { ConfirmDialog } from "@/components/confirm-dialog";

import { UnsavedChangesContext } from "./context";

/** Warns before leaving a form with unsaved changes. */
export function UnsavedChangesProvider({ children }: { children: ReactNode }) {
  const [hasChanges, setHasChanges] = useState(false);
  const [pendingAction, setPendingAction] = useState<(() => void) | null>(null);
  const blocker = useBlocker(hasChanges);

  useBeforeUnload((event) => {
    if (hasChanges) event.preventDefault();
  });

  function confirmLeave(action: () => void) {
    if (hasChanges) {
      setPendingAction(() => action);
    } else {
      action();
    }
  }

  return (
    <UnsavedChangesContext value={{ setHasChanges, confirmLeave }}>
      {children}
      <ConfirmDialog
        open={pendingAction !== null || blocker.state === "blocked"}
        onOpenChange={(open) => {
          if (open) return;
          setPendingAction(null);
          blocker.reset?.();
        }}
        onConfirm={() => {
          pendingAction?.();
          setPendingAction(null);
          blocker.proceed?.();
        }}
        title="Discard unsaved changes?"
        description="Your changes to this page have not been saved."
        confirmLabel="Discard"
        variant="danger"
      />
    </UnsavedChangesContext>
  );
}
