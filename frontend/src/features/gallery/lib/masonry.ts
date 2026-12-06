interface Dimensions {
  width?: number | null;
  height?: number | null;
}

/** Width to height ratio used when the size is unknown, the shape of most videos. */
const DEFAULT_ASPECT_RATIO = 16 / 9;

/** Returns width divided by height. */
export function aspectRatio({ width, height }: Dimensions): number {
  return width && height ? width / height : DEFAULT_ASPECT_RATIO;
}

/** Splits items into equally wide columns, adding each to the shortest column so far. */
export function layoutMasonry<T extends Dimensions>(
  items: readonly T[],
  columnCount: number,
): T[][] {
  const columns: T[][] = Array.from({ length: columnCount }, () => []);
  const heights = Array.from({ length: columnCount }, () => 0);

  for (const item of items) {
    const shortest = heights.indexOf(Math.min(...heights));
    columns[shortest]?.push(item);
    heights[shortest] = (heights[shortest] ?? 0) + 1 / aspectRatio(item);
  }
  return columns;
}
