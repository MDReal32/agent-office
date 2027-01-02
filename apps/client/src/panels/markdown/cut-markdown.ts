import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

import { BLOCK_MARGINS } from "./const";
import { cutMarkdownList } from "./cut-markdown-list";
import { estimateBlockHeight } from "./estimate-block-height";
import { listMarkdownElements } from "./list-markdown-elements";
import { MARKDOWN_COMPONENTS } from "./markdown-components";
import type { MarkdownElement } from "./types/markdown-element";
import type { MarkdownPiece } from "./types/markdown-piece";

const readTag = ({ type, props }: MarkdownElement) => (typeof type === "string" ? type : (props.node?.tagName ?? ""));

/**
 * Formats a section as `ChatMarkdown` does and takes the finished result apart, so every piece looks as it
 * does in the whole. A list with a style of its own, such as a task list, stays in one piece.
 */
export const cutMarkdown = (section: string, idPrefix: string): MarkdownPiece[] => {
  const { props } = Markdown({
    children: section,
    remarkPlugins: [remarkGfm],
    remarkRehypeOptions: { clobberPrefix: idPrefix },
    components: MARKDOWN_COMPONENTS
  }) as MarkdownElement;
  const blocks = listMarkdownElements(props.children);

  return blocks.flatMap((element, index) => {
    const tag = readTag(element);
    const next = blocks[index + 1];
    const bottom = element.props.className ? 0 : (BLOCK_MARGINS[tag]?.bottom ?? 0);
    const nextTop = next?.props.className ? 0 : BLOCK_MARGINS[next ? readTag(next) : ""]?.top;
    const overlap = next ? Math.min(bottom, nextTop ?? 0) : bottom;
    if ((tag !== "ul" && tag !== "ol") || element.props.className) {
      return [{ element, overlap, estimatedHeight: estimateBlockHeight(element.props.node) }];
    }

    const items = cutMarkdownList(element);
    return items.map((item, at) => (at === items.length - 1 ? { ...item, overlap } : item));
  });
};
