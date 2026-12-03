import { describe, expect, it } from "vitest";

import { resolveDataDirectory } from "./resolve-data-directory";

describe("resolveDataDirectory", () => {
  it("keeps the data beside the office when no folder is set", () => {
    expect(resolveDataDirectory("/office", undefined)).toBe("/office/data");
  });

  it("reads a relative folder from the office's root", () => {
    expect(resolveDataDirectory("/office", "var/history")).toBe("/office/var/history");
  });

  it("keeps an absolute folder", () => {
    expect(resolveDataDirectory("/office", "/srv/office-data")).toBe("/srv/office-data");
  });
});
