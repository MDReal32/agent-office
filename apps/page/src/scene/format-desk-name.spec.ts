import { describe, expect, it } from "vitest";

import { formatDeskName } from "./format-desk-name";

describe("formatDeskName", () => {
  it("shows only the role for a department agent", () => {
    expect(
      formatDeskName({ id: "programming-backend", kind: "agent", roomId: "programming", department: "programming" })
    ).toBe("backend");
    expect(formatDeskName({ id: "po-proxy", kind: "agent", roomId: "management", department: "po" })).toBe("proxy");
  });

  it("shows the whole id for anyone else", () => {
    expect(formatDeskName({ id: "Explore", kind: "agent", roomId: "lobby", department: null })).toBe("Explore");
  });
});
