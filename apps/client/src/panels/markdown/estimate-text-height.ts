const CHARACTERS_PER_LINE = 48;
const LINE_HEIGHT_PX = 20;

/** About how high a text stands on a phone, in pixels, for as long as it hasn't been drawn and measured. */
export const estimateTextHeight = (text: string) =>
  text.split("\n").reduce((height, line) => height + Math.ceil(line.length / CHARACTERS_PER_LINE) * LINE_HEIGHT_PX, 0);
