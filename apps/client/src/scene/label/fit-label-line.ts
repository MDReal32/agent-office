import { LABEL_FONT_SCALES, LABEL_MAX_WRAPPED_LINES } from "./const";
import { truncateLabelLine } from "./truncate-label-line";
import type { LabelLine } from "./types/label-line";
import type { MeasureLine } from "./types/measure-line";
import { wrapLabelLine } from "./wrap-label-line";

/**
 * Fits one line inside `maxWidth` at the largest of `LABEL_FONT_SCALES` that wraps it into at most
 * `LABEL_MAX_WRAPPED_LINES` lines that each fit, all of them one size. A line that fits at none is
 * wrapped at the smallest, and what is still too wide or left over after the last line is cut off
 * behind an ellipsis.
 */
export const fitLabelLine = (line: LabelLine, maxWidth: number, measure: MeasureLine) => {
  const wrapped = LABEL_FONT_SCALES.map(scale =>
    wrapLabelLine({ ...line, fontSize: Math.round(line.fontSize * scale * 10) / 10 }, maxWidth, measure)
  );
  const fitting = wrapped.find(
    parts => parts.length <= LABEL_MAX_WRAPPED_LINES && parts.every(part => measure(part) <= maxWidth)
  );

  if (fitting) {
    return fitting;
  }

  const smallest = wrapped.at(-1) ?? [line];
  const kept = smallest.slice(0, LABEL_MAX_WRAPPED_LINES);
  const last = kept.at(-1);
  if (last && smallest.length > kept.length) {
    kept[kept.length - 1] = {
      ...last,
      text: smallest
        .slice(kept.length - 1)
        .map(part => part.text)
        .join(" ")
    };
  }

  return kept.map(part => truncateLabelLine(part, maxWidth, measure));
};
