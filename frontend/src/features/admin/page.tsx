import { useEffect, useState } from "react";
import { useNavigate } from "react-router";

import { useAuthStore } from "@/store/auth";

import { ArtistsAdminTab } from "./artists/tab";
import { ArtworksAdminTab } from "./artworks/tab";
import { PerformancesAdminTab } from "./performances/tab";
import { SongsAdminTab } from "./songs/tab";
import { SoundbitesAdminTab } from "./soundbites/tab";
import { visibleAdminTabs, type AdminTabId } from "./tabs";
import { TagsAdminTab } from "./tags/tab";
import { UsersAdminTab } from "./users/tab";

export function AdminPage() {
  const navigate = useNavigate();
  const user = useAuthStore((state) => state.user);
  const [selectedTab, setSelectedTab] = useState<AdminTabId | null>(null);

  const visibleTabs = visibleAdminTabs(user?.capabilities ?? []);
  const activeTab = (visibleTabs.find((tab) => tab.id === selectedTab) ?? visibleTabs[0])?.id;
  const isForbidden = user !== null && activeTab === undefined;

  useEffect(() => {
    if (isForbidden) {
      void navigate("/", { replace: true });
    }
  }, [isForbidden, navigate]);

  if (activeTab === undefined) return null;

  return (
    <div className="admin-page">
      <div className="admin-tabs">
        {visibleTabs.map((tab) => (
          <button
            key={tab.id}
            className={activeTab === tab.id ? "admin-tab admin-tab--active" : "admin-tab"}
            onClick={() => {
              setSelectedTab(tab.id);
            }}
          >
            {tab.label}
          </button>
        ))}
      </div>
      <div className="admin-content">
        {activeTab === "users" && <UsersAdminTab />}
        {activeTab === "performances" && <PerformancesAdminTab />}
        {activeTab === "soundbites" && <SoundbitesAdminTab />}
        {activeTab === "songs" && <SongsAdminTab />}
        {activeTab === "artists" && <ArtistsAdminTab />}
        {activeTab === "artworks" && <ArtworksAdminTab />}
        {activeTab === "tags" && <TagsAdminTab />}
      </div>
    </div>
  );
}
