import { useVirtualizer } from "@tanstack/react-virtual";
import { memo, type RefObject, useCallback, useMemo, useRef } from "react";

import { ChatMarkdown } from "./ChatMarkdown";
import { estimateTextHeight } from "./estimate-text-height";
import { splitMarkdownSections } from "./split-markdown-sections";
import { useScrollMargin } from "./use-scroll-margin";

interface LongMarkdownProps {
  text: string;
  scroller: RefObject<HTMLElement | null>;
}

/**
 * A text of many pages, of which only the pieces on the screen and the next ones are on the page. The
 * others are worked out as they are scrolled to, so its length costs nothing.
 */
export const LongMarkdown = memo(({ text, scroller }: LongMarkdownProps) => {
  const list = useRef<HTMLDivElement>(null);
  const sections = useMemo(() => splitMarkdownSections(text), [text]);
  const heights = useMemo(() => sections.map(section => estimateTextHeight(section.text)), [sections]);
  const scrollMargin = useScrollMargin(list, scroller);
  const virtualizer = useVirtualizer({
    count: sections.length,
    getScrollElement: () => scroller.current,
    estimateSize: useCallback(index => heights[index] ?? 0, [heights]),
    overscan: 2,
    scrollMargin,
    useFlushSync: false
  });

  return (
    <div ref={list} className="relative shrink-0" style={{ height: virtualizer.getTotalSize() }}>
      {virtualizer.getVirtualItems().map(({ index, key, start }) => {
        const section = sections[index];
        return (
          section && (
            <div
              key={key}
              ref={virtualizer.measureElement}
              data-index={index}
              className={`absolute inset-x-0 top-0 ${section.hasHeading && index > 0 ? "pt-4" : "pt-1"}`}
              style={{ transform: `translateY(${start - scrollMargin}px)` }}
            >
              <ChatMarkdown text={section.text} />
            </div>
          )
        );
      })}
    </div>
  );
});
