import { useLayoutEffect, useRef, useState } from "react";

const MIN_COLUMN_WIDTH_PX = 220;
const GAP_PX = 12;

/** Returns a ref for the grid element and how many columns fit in it, updated on resize. */
export function useColumnCount() {
  const gridRef = useRef<HTMLDivElement>(null);
  const [columnCount, setColumnCount] = useState(1);

  useLayoutEffect(() => {
    const grid = gridRef.current!;
    const update = () => {
      const fitting = Math.floor((grid.clientWidth + GAP_PX) / (MIN_COLUMN_WIDTH_PX + GAP_PX));
      setColumnCount(Math.max(1, fitting));
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(grid);
    return () => {
      observer.disconnect();
    };
  }, []);

  return { gridRef, columnCount };
}
