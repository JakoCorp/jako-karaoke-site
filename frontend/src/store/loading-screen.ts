import { create } from "zustand";
import { persist } from "zustand/middleware";

interface LoadingScreenState {
  /** Whether opening the site shows the loading screen. */
  readonly enabled: boolean;
  /** Turns the loading screen on or off. */
  setEnabled: (enabled: boolean) => void;
}

/** Loading screen preference. */
export const useLoadingScreenStore = create<LoadingScreenState>()(
  persist(
    (set) => ({
      enabled: true,
      setEnabled: (enabled) => {
        set({ enabled });
      },
    }),
    { name: "loading-screen-settings" },
  ),
);
