import { Outlet } from "react-router";

import { GalleryFrame } from "../components/gallery-frame";

/** The layout shared by the gallery and artwork pages, so the search box carries over. */
export function GalleryLayout() {
  return (
    <GalleryFrame resultsPath="/gallery">
      <Outlet />
    </GalleryFrame>
  );
}
