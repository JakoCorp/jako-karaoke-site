export type AdminTabId =
  | "users"
  | "performances"
  | "soundbites"
  | "songs"
  | "artists"
  | "artworks"
  | "tags"
  | "pages"
  | "loading-screens";

interface AdminTab {
  readonly id: AdminTabId;
  readonly label: string;
  readonly capability: string;
}

const ALL_TABS: readonly AdminTab[] = [
  { id: "users", label: "Users", capability: "capabilities:manage" },
  { id: "performances", label: "Performances", capability: "performances:manage_any" },
  { id: "soundbites", label: "Soundbites", capability: "soundbites:manage_any" },
  { id: "songs", label: "Songs", capability: "songs:manage_any" },
  { id: "artists", label: "Artists", capability: "artists:manage_any" },
  { id: "artworks", label: "Artworks", capability: "artworks:manage_any" },
  { id: "tags", label: "Tags", capability: "tags:manage_any" },
  { id: "pages", label: "Pages", capability: "pages:manage_any" },
  { id: "loading-screens", label: "Loading screens", capability: "loading_screens:manage_any" },
];

/** Admin tabs a user with the given capabilities can open. The admin page is closed to users with none. */
export function visibleAdminTabs(capabilities: readonly string[]): AdminTab[] {
  return ALL_TABS.filter((tab) => capabilities.includes(tab.capability));
}
