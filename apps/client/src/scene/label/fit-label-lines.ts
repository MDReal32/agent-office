import { fitLabelLine } from "./fit-label-line";
import type { LabelLine } from "./types/label-line";
import type { MeasureLine } from "./types/measure-line";

/**
 * Fits every line of a label inside `maxWidth`, each on its own, as `fitLabelLine` does.
 */
export const fitLabelLines = (lines: LabelLine[], maxWidth: number, measure: MeasureLine) =>
  lines.flatMap(line => fitLabelLine(line, maxWidth, measure));
