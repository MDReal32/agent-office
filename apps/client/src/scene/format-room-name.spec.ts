import { describe, expect, it } from "vitest";

import { formatRoomName } from "./format-room-name";

describe("formatRoomName", () => {
  it("capitalizes a room's id, whatever it is called, except the words with a spelling of their own", () => {
    expect(formatRoomName("cyber-security")).toBe("Cyber security");
    expect(formatRoomName("pm")).toBe("PM");
    expect(formatRoomName("seo-and-ux")).toBe("SEO and UX");
    expect(formatRoomName("constructor")).toBe("Constructor");
  });
});
