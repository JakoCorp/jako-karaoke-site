import { useEffect, useState } from "react";
import { useNavigate } from "react-router";

import { useAuthStore } from "@/store/auth";

import { ArtistsAdminTab } from "./artists/tab";
import { ArtworksAdminTab } from "./artworks/tab";
import { LoadingScreensAdminTab } from "./loading-screens/tab";
import { PagesAdminTab } from "./pages/tab";
import { PerformancesAdminTab } from "./performances/tab";
import { SongsAdminTab } from "./songs/tab";
import { SoundbitesAdminTab } from "./soundbites/tab";
import { visibleAdminTabs, type AdminTabId } from "./tabs";
import { TagsAdminTab } from "./tags/tab";
import { useConfirmLeave } from "./unsaved-changes/context";
import { UnsavedChangesProvider } from "./unsaved-changes/provider";
import { UsersAdminTab } from "./users/tab";

function AdminTabs() {
  const navigate = useNavigate();
  const confirmLeave = useConfirmLeave();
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
              if (tab.id === activeTab) return;
              confirmLeave(() => {
                setSelectedTab(tab.id);
              });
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
        {activeTab === "pages" && <PagesAdminTab />}
        {activeTab === "loading-screens" && <LoadingScreensAdminTab />}
      </div>
    </div>
  );
}

export function AdminPage() {
  return (
    <UnsavedChangesProvider>
      <AdminTabs />
    </UnsavedChangesProvider>
  );
}
