/**
 * The plate behind a label's lines, in CSS pixels. A label with a `maxWidth` fits its lines inside it,
 * padding included; one without grows to its longest line.
 */
export interface LabelStyle {
  background: string;
  paddingX: number;
  paddingY: number;
  lineGap: number;
  radius: number;
  maxWidth?: number;
}
