import { describe, expect, it } from "vitest";

import { splitMarkdownSections } from "./split-markdown-sections";

describe("splitMarkdownSections", () => {
  it("starts a section at each larger heading and loses nothing", () => {
    const text = "Intro\n\n# One\ntext\n#### Deeper\n\n### Two\nend";

    expect(splitMarkdownSections(text)).toEqual(["Intro\n", "# One\ntext\n#### Deeper\n", "### Two\nend"]);
  });

  it("leaves a code block whole", () => {
    expect(splitMarkdownSections("```\n# not a heading\n```")).toHaveLength(1);
  });

  it.each(["[^1]: A note.", "[link]: https://example.org", "<!--"])("keeps a text with %s whole", line => {
    expect(splitMarkdownSections(`# One\n\n${line}\n\n# Two`)).toHaveLength(1);
  });
});
