import type { LabelLine } from "./label-line";

/**
 * How wide a line's text is drawn in its font, in CSS pixels.
 */
export type MeasureLine = (line: LabelLine) => number;
