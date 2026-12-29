import { useVirtualizer } from "@tanstack/react-virtual";
import { memo, type RefObject, useCallback, useRef } from "react";

import { PiecesMeasuredAhead } from "./PiecesMeasuredAhead";
import { useListPlace } from "./use-list-place";
import { useMarkdownPieces } from "./use-markdown-pieces";

/** Pieces kept ready on each side of the screen, about two phone screens, so a fast swipe meets no gap. */
const PIECES_AHEAD = 12;

interface LongMarkdownProps {
  text: string;
  scroller: RefObject<HTMLElement | null>;
}

/**
 * A text of many pages that looks just as `ChatMarkdown` draws it, while only the pieces on the screen
 * and next to it are on the page. Scrolling moves nothing and draws no piece twice.
 */
export const LongMarkdown = memo(({ text, scroller }: LongMarkdownProps) => {
  const list = useRef<HTMLDivElement>(null);
  const { start, width } = useListPlace(list, scroller);
  const shown = useMarkdownPieces(text);
  const { pieces } = shown;
  const virtualizer = useVirtualizer<HTMLElement, HTMLDivElement>({
    count: pieces.length,
    getScrollElement: () => scroller.current,
    estimateSize: useCallback(index => pieces[index]?.estimatedHeight ?? 0, [pieces]),
    measureElement: (element, entry, { indexFromElement }) =>
      (entry?.borderBoxSize[0]?.blockSize ?? element.getBoundingClientRect().height) -
      (pieces[indexFromElement(element)]?.overlap ?? 0),
    overscan: PIECES_AHEAD,
    scrollMargin: start,
    useFlushSync: false,
    directDomUpdates: true,
    directDomUpdatesMode: "position"
  });

  return (
    <div
      ref={element => {
        list.current = element;
        virtualizer.containerRef(element);
      }}
      className="relative"
    >
      {virtualizer.getVirtualItems().map(({ index, key }) => (
        <div
          key={key}
          ref={virtualizer.measureElement}
          data-index={index}
          className={`absolute inset-x-0 ${index === 0 ? "[&>*:first-child]:mt-0!" : ""}`}
        >
          {pieces[index]?.element}
        </div>
      ))}
      <PiecesMeasuredAhead
        key={`${width} ${shown.text}`}
        pieces={pieces}
        onMeasured={(index, height) => virtualizer.resizeItem(index, height - (pieces[index]?.overlap ?? 0))}
      />
    </div>
  );
});
