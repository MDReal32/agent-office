import { describe, expect, it } from "vitest";

import { formatDeskName } from "./format-desk-name";

describe("formatDeskName", () => {
  it("shows only the role for an agent named after its department", () => {
    expect(formatDeskName({ id: "programming-backend", kind: "agent", roomId: "programming" })).toBe("backend");
  });

  it("shows the whole id for anyone else", () => {
    expect(formatDeskName({ id: "Explore", kind: "agent", roomId: "lobby" })).toBe("Explore");
  });
});
