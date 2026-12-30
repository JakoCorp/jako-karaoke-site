import { createBrowserRouter } from "react-router";

import { AboutPage } from "@/features/about";
import { AdminPage } from "@/features/admin";
import { ArtistDetailPage, ArtistsPage } from "@/features/artists";
import { FavoritesPage } from "@/features/favorites";
import { ArtworkDetailPage, GalleryLayout, GalleryPage } from "@/features/gallery";
import { HomePage } from "@/features/home";
import { LocalPage } from "@/features/local";
import { PerformanceDetailPage } from "@/features/performances";
import { MyPlaylistsPage, PlaylistDetailPage, PublicPlaylistsPage } from "@/features/playlists";
import { SearchPage } from "@/features/search";
import { SettingsPage } from "@/features/settings";
import { SongDetailPage } from "@/features/songs";
import { SoundbitesPage } from "@/features/soundbites";
import { RootErrorBoundary } from "@/layouts/root-error-boundary";
import { RootLayout } from "@/layouts/root-layout";

export const router = createBrowserRouter([
  {
    path: "/",
    element: <RootLayout />,
    errorElement: <RootErrorBoundary />,
    children: [
      { index: true, element: <HomePage /> },
      { path: "about/:slug?", element: <AboutPage /> },
      { path: "admin", element: <AdminPage /> },
      { path: "artist/:id", element: <ArtistDetailPage /> },
      { path: "artists", element: <ArtistsPage /> },
      {
        element: <GalleryLayout />,
        children: [
          { path: "artwork/:id", element: <ArtworkDetailPage /> },
          { path: "gallery", element: <GalleryPage /> },
        ],
      },
      { path: "favorites", element: <FavoritesPage /> },
      { path: "local", element: <LocalPage /> },
      { path: "my-playlists", element: <MyPlaylistsPage /> },
      { path: "performance/:id", element: <PerformanceDetailPage /> },
      { path: "playlist/:id", element: <PlaylistDetailPage /> },
      { path: "public-playlists", element: <PublicPlaylistsPage /> },
      { path: "search", element: <SearchPage /> },
      { path: "settings", element: <SettingsPage /> },
      { path: "song/:id", element: <SongDetailPage /> },
      { path: "soundbites", element: <SoundbitesPage /> },
    ],
  },
]);
