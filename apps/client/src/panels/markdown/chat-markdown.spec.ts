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

  it("shows a link that leads nowhere from the page as text", () => {
    const html = renderToStaticMarkup(
      createElement(ChatMarkdown, {
        text: "[run](javascript:alert(1)) [data](data:text/html,x) [the file](apps/main.ts:12) [site](https://example.com)"
      })
    );

    expect(html.match(/<a /g)).toHaveLength(1);
    expect(html).toContain('href="https://example.com"');
    expect(html).toContain('<span title="apps/main.ts:12">the file</span>');
    expect(html).not.toContain("javascript:");
  });

  it("jumps to a footnote in its own message", () => {
    const text = "Done[^1]\n\n[^1]: Except the labels.";
    const html = renderToStaticMarkup(
      createElement("div", null, createElement(ChatMarkdown, { text }), createElement(ChatMarkdown, { text }))
    );
    const links = [...html.matchAll(/href="#([^"]+)"/g)].map(([, id]) => id);

    expect(html).not.toContain("_blank");
    expect(new Set(links).size).toBe(4);
    expect(links.every(id => html.split(`id="${id}"`).length === 2)).toBe(true);
  });
});
