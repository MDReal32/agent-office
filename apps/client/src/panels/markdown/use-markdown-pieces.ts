import { useEffect, useId, useRef, useState } from "react";

import { cutMarkdown } from "./cut-markdown";
import { splitMarkdownSections } from "./split-markdown-sections";
import type { MarkdownPiece } from "./types/markdown-piece";

/**
 * A long text's pieces, one section worked out per frame so the page never stands still for it. The first
 * text appears section by section; a later one takes its place only when all of it is there.
 */
export const useMarkdownPieces = (text: string) => {
  const idPrefix = `${useId()}-`;
  const hasShown = useRef(false);
  const [shown, setShown] = useState<{ text: string; pieces: MarkdownPiece[] }>({ text, pieces: [] });

  useEffect(() => {
    const sections = splitMarkdownSections(text);
    const showsParts = !hasShown.current;
    let pieces: MarkdownPiece[] = [];
    let frame = 0;
    const workOut = (index: number) => {
      const section = sections[index];
      if (section === undefined) {
        hasShown.current = true;
        setShown({ text, pieces });
        return;
      }
      pieces = [...pieces, ...cutMarkdown(section, idPrefix)];
      if (showsParts) {
        setShown({ text, pieces });
      }
      frame = requestAnimationFrame(() => workOut(index + 1));
    };
    workOut(0);

    return () => cancelAnimationFrame(frame);
  }, [text, idPrefix]);

  return shown;
};
