import type { BlockMargins } from "./types/block-margins";

/** The space each block keeps above and below, in pixels, as `MARKDOWN_COMPONENTS` styles it. */
export const BLOCK_MARGINS: Partial<Record<string, BlockMargins>> = {
  p: { top: 8, bottom: 8 },
  ul: { top: 8, bottom: 8 },
  ol: { top: 8, bottom: 8 },
  blockquote: { top: 8, bottom: 8 },
  pre: { top: 8, bottom: 8 },
  table: { top: 8, bottom: 8 },
  h1: { top: 12, bottom: 6 },
  h2: { top: 12, bottom: 6 },
  h3: { top: 12, bottom: 6 },
  h4: { top: 12, bottom: 6 },
  hr: { top: 12, bottom: 12 },
  section: { top: 12, bottom: 8 }
};

/** The space between two items of a list, in pixels. */
export const LIST_ITEM_SPACE = 4;
