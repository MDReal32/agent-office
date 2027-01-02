import { labelWords } from "./label-words";
import type { LabelLine } from "./types/label-line";
import type { MeasureLine } from "./types/measure-line";

/**
 * Splits a line too wide for `maxWidth` into as few lines as fit, breaking only where `labelWords`
 * allows, so an id such as `superpowers:code-reviewer` breaks into its words. A word wider than
 * `maxWidth` on its own stays whole on its line.
 */
export const wrapLabelLine = (line: LabelLine, maxWidth: number, measure: MeasureLine) => {
  const texts: string[] = [];

  for (const word of labelWords(line.text)) {
    const last = texts.at(-1);
    if (last !== undefined && measure({ ...line, text: (last + word).trimEnd() }) <= maxWidth) {
      texts[texts.length - 1] = last + word;
    } else {
      texts.push(word);
    }
  }

  return texts.map(text => ({ ...line, text: text.trimEnd() }));
};
