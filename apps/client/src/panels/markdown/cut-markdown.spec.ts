import { createElement, Fragment } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import { cutMarkdown } from "./cut-markdown";

const draw = (text: string) =>
  cutMarkdown(text, "x-").map(({ element }) => renderToStaticMarkup(createElement(Fragment, null, element)));

describe("cutMarkdown", () => {
  it("gives each block and each item of a list a piece of its own", () => {
    expect(draw("## Title\n\nSome text\n\n- one\n- two\n  - deeper")).toHaveLength(4);
  });

  it("numbers a list's items on from its first number", () => {
    expect(draw("3. three\n4. four").map(html => html.match(/start="(\d+)"/)?.[1])).toEqual(["3", "4"]);
  });

  it("keeps the paragraphs in the items of a spaced list, however it is cut", () => {
    expect(draw("- one\n- two\n\n- three").every(html => html.includes("<p"))).toBe(true);
  });

  it("overlaps two neighbours by the smaller of their margins", () => {
    expect(cutMarkdown("## Title\n\ntext\n\n- one\n- two\n\n***\n", "x-").map(({ overlap }) => overlap)).toEqual([
      6, 8, 4, 8, 12
    ]);
  });

  it("leaves a task list whole", () => {
    expect(draw("- [ ] one\n- [x] two")).toHaveLength(1);
  });
});
