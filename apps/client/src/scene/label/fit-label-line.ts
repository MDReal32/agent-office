import { LABEL_FONT_SCALES, LABEL_MAX_WRAPPED_LINES } from "./const";
import { truncateLabelLine } from "./truncate-label-line";
import type { LabelLine } from "./types/label-line";
import type { MeasureLine } from "./types/measure-line";
import { wrapLabelLine } from "./wrap-label-line";

/**
 * Fits one line inside `maxWidth` at the largest of `LABEL_FONT_SCALES` that wraps it into at most
 * `LABEL_MAX_WRAPPED_LINES` lines that each fit, all of them one size. A line that fits at none is
 * wrapped at the smallest, and a word still too wide is cut off behind an ellipsis.
 */
export const fitLabelLine = (line: LabelLine, maxWidth: number, measure: MeasureLine) => {
  const wrapped = LABEL_FONT_SCALES.map(scale =>
    wrapLabelLine({ ...line, fontSize: Math.round(line.fontSize * scale * 10) / 10 }, maxWidth, measure)
  );
  const fitting = wrapped.find(
    parts => parts.length <= LABEL_MAX_WRAPPED_LINES && parts.every(part => measure(part) <= maxWidth)
  );

  return fitting ?? (wrapped.at(-1) ?? [line]).map(part => truncateLabelLine(part, maxWidth, measure));
};
