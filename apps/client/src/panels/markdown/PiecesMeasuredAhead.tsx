import { useEffect, useLayoutEffect, useRef, useState } from "react";

import type { MarkdownPiece } from "./types/markdown-piece";

const PIECES_PER_FRAME = 12;

interface PiecesMeasuredAheadProps {
  pieces: MarkdownPiece[];
  onMeasured: (index: number, height: number) => void;
}

/**
 * Lays out a few pieces per frame out of sight and tells their heights, so that nothing has to move
 * when they are scrolled to. It is gone from the page once all are known, and starts anew under another
 * `key` when the text or its width changes.
 */
export const PiecesMeasuredAhead = ({ pieces, onMeasured }: PiecesMeasuredAheadProps) => {
  const box = useRef<HTMLDivElement>(null);
  const [from, setFrom] = useState(0);
  const batch = pieces
    .slice(from, from + PIECES_PER_FRAME)
    .map(({ element }, offset) => ({ element, index: from + offset }));

  useLayoutEffect(() => {
    for (const [index, child] of [...(box.current?.children ?? [])].entries()) {
      onMeasured(from + index, child.getBoundingClientRect().height);
    }
  });

  useEffect(() => {
    if (batch.length === 0) {
      return;
    }
    const frame = requestAnimationFrame(() => setFrom(from + batch.length));
    return () => cancelAnimationFrame(frame);
  }, [from, batch.length]);

  if (batch.length === 0) {
    return null;
  }
  return (
    <div ref={box} aria-hidden inert className="invisible absolute inset-x-0 top-0 h-0 overflow-clip">
      {batch.map(({ element, index }) => (
        <div key={index} className={`flow-root ${index === 0 ? "[&>*:first-child]:mt-0!" : ""}`}>
          {element}
        </div>
      ))}
    </div>
  );
};
