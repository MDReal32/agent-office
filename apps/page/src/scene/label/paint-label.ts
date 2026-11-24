import { LABEL_FONT_FAMILY, LABEL_PIXEL_RATIO } from "./const";
import { fitLabelLines } from "./fit-label-lines";
import type { LabelLine } from "./types/label-line";
import type { LabelStyle } from "./types/label-style";

const fontOf = ({ fontSize, fontWeight }: LabelLine) => `${fontWeight} ${fontSize}px ${LABEL_FONT_FAMILY}`;

/**
 * Paints a label's plate and its lines, centred one under another, onto a new canvas, and returns it
 * with the label's size in CSS pixels. With a `maxWidth` in its style, long lines are fitted first. The canvas is `LABEL_PIXEL_RATIO` times that size.
 */
export const paintLabel = (givenLines: LabelLine[], style: LabelStyle) => {
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");
  if (!context) {
    throw new Error("this browser gives no 2D canvas to paint the office's labels on");
  }

  const measure = (line: LabelLine) => {
    context.font = fontOf(line);
    context.letterSpacing = `${line.letterSpacing ?? 0}px`;
    return context.measureText(line.text).width;
  };
  const lines =
    style.maxWidth === undefined ? givenLines : fitLabelLines(givenLines, style.maxWidth - 2 * style.paddingX, measure);
  const widths = lines.map(measure);
  const width = Math.ceil(Math.max(...widths) + 2 * style.paddingX);
  const textHeight = lines.reduce((total, { fontSize }) => total + fontSize * 1.25, 0);
  const height = Math.ceil(textHeight + style.lineGap * (lines.length - 1) + 2 * style.paddingY);

  canvas.width = width * LABEL_PIXEL_RATIO;
  canvas.height = height * LABEL_PIXEL_RATIO;
  context.scale(LABEL_PIXEL_RATIO, LABEL_PIXEL_RATIO);

  context.fillStyle = style.background;
  context.beginPath();
  context.roundRect(0, 0, width, height, style.radius);
  context.fill();

  context.textAlign = "center";
  context.textBaseline = "middle";
  let lineTop = style.paddingY;
  for (const line of lines) {
    const lineHeight = line.fontSize * 1.25;
    context.font = fontOf(line);
    context.letterSpacing = `${line.letterSpacing ?? 0}px`;
    context.fillStyle = line.color;
    context.fillText(line.text, width / 2, lineTop + lineHeight / 2);
    lineTop += lineHeight + style.lineGap;
  }

  return { canvas, width, height };
};
