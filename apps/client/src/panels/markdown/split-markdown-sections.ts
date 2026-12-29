const HEADING = /^#{1,3} /;
const FENCE = /^ {0,3}(```|~~~)/;
const REACHES_OTHER_SECTIONS = /^ {0,3}(\[[^\]]+\]:|<[!?]|<(pre|script|style|textarea)\b)/i;

/**
 * Cuts a text before its larger headings. A heading ends whatever stood before it, so the sections look
 * the same formatted one by one as in one go. A text with something that can reach past a heading, such
 * as a footnote or a comment, stays whole.
 */
export const splitMarkdownSections = (text: string): string[] => {
  const lines = text.split("\n");
  if (lines.some(line => REACHES_OTHER_SECTIONS.test(line))) {
    return [text];
  }

  const starts = [0];
  let isInFence = false;
  for (const [index, line] of lines.entries()) {
    if (index > 0 && !isInFence && HEADING.test(line)) {
      starts.push(index);
    }
    if (FENCE.test(line)) {
      isInFence = !isInFence;
    }
  }

  return starts.map((line, index) => lines.slice(line, starts[index + 1]).join("\n"));
};
