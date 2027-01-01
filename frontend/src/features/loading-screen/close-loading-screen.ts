const MIN_VISIBLE_MS = 2000;
const MAX_WAIT_MS = 5000;
const FADE_MS = 200;

function sleep(milliseconds: number): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, milliseconds);
  });
}

/** Closes the loading screen once `ready` settles or after a minimum time. */
export async function closeLoadingScreen(ready: Promise<unknown>): Promise<void> {
  await Promise.race([Promise.allSettled([ready]), sleep(MAX_WAIT_MS)]);

  const loadingScreen = document.querySelector("#loading-screen");
  if (!loadingScreen) return;

  const hasAnimation = loadingScreen.childElementCount > 0;
  if (hasAnimation) {
    const shownAt = performance.getEntriesByName("loading-screen")[0]?.startTime ?? 0;
    await sleep(shownAt + MIN_VISIBLE_MS - performance.now());
  }

  await loadingScreen.animate({ opacity: 0 }, { duration: FADE_MS, fill: "forwards" }).finished;
  loadingScreen.remove();
}
