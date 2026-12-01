import { describe, expect, it } from "vitest";

import { parseCheckoutStatus } from "./parse-checkout-status";

describe("parseCheckoutStatus", () => {
  it("finds nothing in the way of a clean branch that is up to date with its upstream", () => {
    expect(parseCheckoutStatus("## develop...origin/develop\n")).toEqual([]);
  });

  it("finds nothing in the way of a clean branch that is only behind its upstream", () => {
    expect(parseCheckoutStatus("## develop...origin/develop [behind 3]\n")).toEqual([]);
  });

  it("reports changes that are not committed", () => {
    const output = "## develop...origin/develop\n M apps/server/office/src/main.ts\nA  docs/new.md\n";

    expect(parseCheckoutStatus(output)).toEqual(["the checkout has uncommitted changes"]);
  });

  it("reports untracked files apart from changes", () => {
    const output = "## develop...origin/develop\n?? notes.md\n";

    expect(parseCheckoutStatus(output)).toEqual(["the checkout has untracked files"]);
  });

  it("reports both when the checkout has changes and untracked files", () => {
    const output = "## develop...origin/develop\n M a.ts\n?? b.ts\n";

    expect(parseCheckoutStatus(output)).toEqual([
      "the checkout has uncommitted changes",
      "the checkout has untracked files"
    ]);
  });

  it("reports commits that are not pushed", () => {
    expect(parseCheckoutStatus("## feat/x...origin/feat/x [ahead 2]\n")).toEqual([
      "the branch has commits that are not pushed"
    ]);
    expect(parseCheckoutStatus("## feat/x...origin/feat/x [ahead 1, behind 4]\n")).toEqual([
      "the branch has commits that are not pushed"
    ]);
  });

  it("reports a branch without an upstream", () => {
    expect(parseCheckoutStatus("## feat/x\n")).toEqual(["the branch has no upstream"]);
    expect(parseCheckoutStatus("## No commits yet on main\n")).toEqual(["the branch has no upstream"]);
  });

  it("reports a branch whose upstream is gone as having none", () => {
    expect(parseCheckoutStatus("## feat/x...origin/feat/x [gone]\n")).toEqual(["the branch has no upstream"]);
  });

  it("reports a detached HEAD, and no upstream besides", () => {
    expect(parseCheckoutStatus("## HEAD (no branch)\n")).toEqual(["HEAD is detached"]);
  });

  it("lists every reason together", () => {
    const output = "## feat/x...origin/feat/x [ahead 1]\n M a.ts\n?? b.ts\n";

    expect(parseCheckoutStatus(output)).toEqual([
      "the checkout has uncommitted changes",
      "the checkout has untracked files",
      "the branch has commits that are not pushed"
    ]);
  });
});
