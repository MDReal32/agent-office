import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import { ChatMarkdown } from "./ChatMarkdown";

describe("ChatMarkdown", () => {
  it("links to an image instead of loading it, and shows raw HTML as text", () => {
    const html = renderToStaticMarkup(
      createElement(ChatMarkdown, { text: "![chart](https://example.com/chart.png) <img src=x onerror=alert(1)>" })
    );

    expect(html).not.toContain("<img");
    expect(html).toContain('href="https://example.com/chart.png"');
    expect(html).toContain(">chart</a>");
  });
});
