import { describe, expect, it } from "vitest";

import { splitList } from "./split-list";

describe("splitList", () => {
  it("names each item once, without blanks", () => {
    expect(splitList(" Read, Grep,,Glob ,")).toEqual(["Read", "Grep", "Glob"]);
    expect(splitList(" ")).toEqual([]);
  });

  it("keeps a comma inside brackets in its name", () => {
    expect(splitList("Read, Bash(git add:*, git commit:*), Agent(a(b, c), d)")).toEqual([
      "Read",
      "Bash(git add:*, git commit:*)",
      "Agent(a(b, c), d)"
    ]);
    expect(splitList("a), b")).toEqual(["a)", "b"]);
  });
});
