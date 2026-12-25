import { describe, expect, it } from "vitest";

import { LABEL_ELLIPSIS, LABEL_FONT_SCALES } from "./const";
import { fitLabelLines } from "./fit-label-lines";
import type { LabelLine } from "./types/label-line";

const measure = ({ text, fontSize }: LabelLine) => [...text].length * fontSize * 0.5;

const lineOf = (text: string): LabelLine => ({ text, fontSize: 14, fontWeight: 500, color: "#f1f5f9" });

const MAX_WIDTH = 72;

const textsOf = (lines: LabelLine[]) => lines.map(({ text }) => text);

describe("fitLabelLines", () => {
  it("leaves a line that fits as it is", () => {
    expect(fitLabelLines([lineOf("Orkhan")], MAX_WIDTH, measure)).toEqual([lineOf("Orkhan")]);
  });

  it("breaks a long id after its hyphens and colons, keeping as much on each line as fits", () => {
    expect(textsOf(fitLabelLines([lineOf("claude-code-guide")], MAX_WIDTH, measure))).toEqual([
      "claude-",
      "code-guide"
    ]);
    expect(textsOf(fitLabelLines([lineOf("statusline-setup")], MAX_WIDTH, measure))).toEqual(["statusline-", "setup"]);
  });

  it("breaks after a space and drops the space", () => {
    expect(textsOf(fitLabelLines([lineOf("refused Bash")], MAX_WIDTH, measure))).toEqual(["refused", "Bash"]);
  });

  it("shrinks a name that would take more than two lines until it fits in two, both one size", () => {
    const lines = fitLabelLines([lineOf("superpowers:code-reviewer")], MAX_WIDTH, measure);

    expect(textsOf(lines)).toEqual(["superpowers:", "code-reviewer"]);
    expect(lines.map(({ fontSize }) => fontSize)).toEqual([10.5, 10.5]);
    expect(lines.every(line => measure(line) <= MAX_WIDTH)).toBe(true);
  });

  it("cuts a word off behind an ellipsis once it would shrink past the smallest font", () => {
    const [line] = fitLabelLines([lineOf("averyveryverylongagentname")], MAX_WIDTH, measure);

    expect(line.fontSize).toBeGreaterThanOrEqual(14 * Math.min(...LABEL_FONT_SCALES) - 0.1);
    expect(line.text.endsWith(LABEL_ELLIPSIS)).toBe(true);
    expect(measure(line)).toBeLessThanOrEqual(MAX_WIDTH);
  });

  it("keeps a name of many words in two lines", () => {
    const lines = fitLabelLines([lineOf("one of the very many names nobody would ever read")], MAX_WIDTH, measure);

    expect(lines).toHaveLength(2);
    expect(lines[1]?.text.endsWith(LABEL_ELLIPSIS)).toBe(true);
    expect(lines.every(line => measure(line) <= MAX_WIDTH)).toBe(true);
  });

  it("fits every line of a label on its own", () => {
    const caption = { ...lineOf("backend"), fontSize: 10 };

    expect(textsOf(fitLabelLines([caption, lineOf("general-purpose")], MAX_WIDTH, measure))).toEqual([
      "backend",
      "general-",
      "purpose"
    ]);
  });
});
