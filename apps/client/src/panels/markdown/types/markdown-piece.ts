import type { ReactElement } from "react";

/**
 * A block of a formatted text, or one item of its list, that can be put on the page without the others.
 * Its lower margin reaches into the next piece by `overlap` pixels, as margins on a page do.
 */
export interface MarkdownPiece {
  element: ReactElement;
  overlap: number;
  estimatedHeight: number;
}
