import { describe, expect, it } from "vitest";

import { splitMarkdownSections } from "./split-markdown-sections";

const joined = (text: string) =>
  splitMarkdownSections(text)
    .map(section => section.text)
    .join("\n");

describe("splitMarkdownSections", () => {
  it("starts a piece at each larger heading and loses nothing", () => {
    const text = "Intro\n\n# One\ntext\n#### Deeper\n\n### Two\nend";

    expect(splitMarkdownSections(text).map(({ line, hasHeading }) => [line, hasHeading])).toEqual([
      [0, false],
      [2, true],
      [6, true]
    ]);
    expect(joined(text)).toBe(text);
  });

  it("cuts a long list between its items, with what is indented below one left with it", () => {
    const item = `- ${"word ".repeat(100)}\n  more of it`;
    const text = Array.from({ length: 20 }, () => item).join("\n");
    const sections = splitMarkdownSections(text);

    expect(sections.length).toBeGreaterThan(5);
    expect(sections.every(section => section.text.startsWith("- "))).toBe(true);
    expect(joined(text)).toBe(text);
  });

  it("cuts neither a table nor a code block, however long", () => {
    const table = `| a |\n| - |\n${"| some words in a cell |\n".repeat(100)}`;
    const code = `\`\`\`\n${"# not a heading\n\n- not an item\n".repeat(100)}\`\`\``;

    expect(splitMarkdownSections(table)).toHaveLength(1);
    expect(splitMarkdownSections(code)).toHaveLength(1);
  });

  it("keeps a text whole when its pieces may refer to each other", () => {
    expect(splitMarkdownSections("# One\nSee[^1]\n# Two\n\n[^1]: A note.")).toHaveLength(1);
  });
});
