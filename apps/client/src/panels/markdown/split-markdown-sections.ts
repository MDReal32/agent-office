import type { MarkdownSection } from "./types/markdown-section";

const HEADING = /^#{1,3} /;
const FENCE = /^ {0,3}(```|~~~)/;
const LIST_ITEM = /^([-*+]|\d+[.)]) /;
const INDENTED = /^\s/;
const DEFINITION = /^ {0,3}\[[^\]]+\]:/;

/** About a phone's screen of text. A piece that is longer ends at the next place where it can. */
const LONG_PIECE_CHARACTERS = 800;

/**
 * Cuts a text into pieces that can each be drawn alone: before a heading, and in a long part between two
 * paragraphs or list items, but never inside a code block or a table. A text that defines footnotes or
 * links stays whole, since any piece may refer to them.
 */
export const splitMarkdownSections = (text: string): MarkdownSection[] => {
  const lines = text.split("\n");
  if (lines.some(line => DEFINITION.test(line))) {
    return [{ line: 0, text, hasHeading: HEADING.test(text) }];
  }

  const starts = [0];
  let length = 0;
  let isInFence = false;
  for (const [index, line] of lines.entries()) {
    const startsBlock = lines[index - 1] === "" && line !== "" && !INDENTED.test(line);
    const canEndLongPiece = length > LONG_PIECE_CHARACTERS && (startsBlock || LIST_ITEM.test(line));
    if (index > 0 && !isInFence && (HEADING.test(line) || canEndLongPiece)) {
      starts.push(index);
      length = 0;
    }
    if (FENCE.test(line)) {
      isInFence = !isInFence;
    }
    length += line.length;
  }

  return starts.map((line, index) => ({
    line,
    text: lines.slice(line, starts[index + 1]).join("\n"),
    hasHeading: HEADING.test(lines[line] ?? "")
  }));
};
