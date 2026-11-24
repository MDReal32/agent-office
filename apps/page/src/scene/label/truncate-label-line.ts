import { LABEL_ELLIPSIS } from "./const";
import type { LabelLine } from "./types/label-line";
import type { MeasureLine } from "./types/measure-line";

/**
 * Cuts the end off a line too wide for `maxWidth`, behind an ellipsis.
 */
export const truncateLabelLine = (line: LabelLine, maxWidth: number, measure: MeasureLine) => {
  if (measure(line) <= maxWidth) {
    return line;
  }

  const characters = [...line.text];
  const cutAt = (kept: number) => ({ ...line, text: characters.slice(0, kept).join("") + LABEL_ELLIPSIS });
  let kept = characters.length - 1;
  while (kept > 1 && measure(cutAt(kept)) > maxWidth) {
    kept -= 1;
  }

  return cutAt(kept);
};
