import { useState } from "react";
import { useSearchParams } from "react-router";

import { FavoriteArtworksTab } from "@/features/gallery";
import { FavoritesPlaylistTab } from "@/features/playlists";
import { FavoriteSoundbitesTab } from "@/features/soundbites";
import { useAuthStore } from "@/store/auth";

type FavoritesTab = "performances" | "soundbites" | "artworks";

const TABS: { id: FavoritesTab; label: string }[] = [
  { id: "performances", label: "Performances" },
  { id: "soundbites", label: "Soundbites" },
  { id: "artworks", label: "Artworks" },
];

export function FavoritesPage() {
  const user = useAuthStore((s) => s.user);
  const [activeTab, setActiveTab] = useState<FavoritesTab>("performances");
  const [, setSearchParams] = useSearchParams();

  /** Opens `tab` with a cleared search, since the tabs share `query`. */
  function selectTab(tab: FavoritesTab) {
    setActiveTab(tab);
    setSearchParams(
      (prev) => {
        const params = new URLSearchParams(prev);
        params.delete("query");
        return params;
      },
      { replace: true },
    );
  }

  if (!user) {
    return <div className="page-empty">Sign in to see your favorites.</div>;
  }

  return (
    <div>
      <div className="page-header">
        <div className="page-title">Favorites</div>
      </div>
      <div className="favorites-tabs">
        {TABS.map((tab) => (
          <button
            key={tab.id}
            className={
              activeTab === tab.id ? "favorites-tab favorites-tab--active" : "favorites-tab"
            }
            onClick={() => selectTab(tab.id)}
          >
            {tab.label}
          </button>
        ))}
      </div>
      {activeTab === "performances" && <FavoritesPlaylistTab userId={user.id} />}
      {activeTab === "soundbites" && <FavoriteSoundbitesTab userId={user.id} />}
      {activeTab === "artworks" && <FavoriteArtworksTab userId={user.id} />}
    </div>
  );
}
