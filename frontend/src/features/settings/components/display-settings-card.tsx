import { useLoadingScreenStore } from "@/store/loading-screen";

/** Settings card for display preferences, which are saved in the browser. */
export function DisplaySettingsCard() {
  const loadingScreenEnabled = useLoadingScreenStore((state) => state.enabled);
  const setLoadingScreenEnabled = useLoadingScreenStore((state) => state.setEnabled);

  return (
    <section className="settings-section">
      <div className="settings-section-title">Display</div>
      <label className="form-checkbox">
        <input
          type="checkbox"
          checked={loadingScreenEnabled}
          onChange={(event) => {
            setLoadingScreenEnabled(event.target.checked);
          }}
        />
        Show the loading screen
      </label>
    </section>
  );
}
