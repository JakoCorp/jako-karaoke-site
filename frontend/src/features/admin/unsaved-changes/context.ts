import { createContext, use, useEffect } from "react";

interface UnsavedChanges {
  setHasChanges: (hasChanges: boolean) => void;
  confirmLeave: (action: () => void) => void;
}

export const UnsavedChangesContext = createContext<UnsavedChanges>({
  setHasChanges: () => {},
  confirmLeave: (action) => {
    action();
  },
});

/** Confirms discarding unsaved changes before running an action. */
export function useConfirmLeave() {
  return use(UnsavedChangesContext).confirmLeave;
}

/** Marks the current form as having unsaved changes. */
export function useReportUnsavedChanges(hasChanges: boolean) {
  const { setHasChanges } = use(UnsavedChangesContext);

  useEffect(() => {
    setHasChanges(hasChanges);
    return () => {
      setHasChanges(false);
    };
  }, [hasChanges, setHasChanges]);
}
