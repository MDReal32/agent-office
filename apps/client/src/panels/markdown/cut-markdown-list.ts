import { cloneElement } from "react";

import { BLOCK_MARGINS, LIST_ITEM_SPACE } from "./const";
import { estimateBlockHeight } from "./estimate-block-height";
import { listMarkdownElements } from "./list-markdown-elements";
import type { MarkdownElement } from "./types/markdown-element";
import type { MarkdownPiece } from "./types/markdown-piece";

/** A list's items as lists of one, numbered on. Each keeps the space to the next that it has in the whole list. */
export const cutMarkdownList = (list: MarkdownElement): MarkdownPiece[] => {
  const items = listMarkdownElements(list.props.children);
  const isNumbered = list.props.node?.tagName === "ol";
  const edge = BLOCK_MARGINS.ul?.top ?? 0;

  return items.map((item, index) => {
    const isLast = index === items.length - 1;
    const style = {
      marginTop: index === 0 ? edge : LIST_ITEM_SPACE,
      marginBottom: isLast ? edge : LIST_ITEM_SPACE
    };
    const start = isNumbered ? { start: (list.props.start ?? 1) + index } : {};
    return {
      element: cloneElement(list, { ...start, style, children: item }),
      overlap: isLast ? edge : LIST_ITEM_SPACE,
      estimatedHeight: estimateBlockHeight(item.props.node)
    };
  });
};
