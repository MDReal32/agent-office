import { describe, expect, it } from "vitest";

import { formatRoomName } from "./format-room-name";

describe("formatRoomName", () => {
  it("capitalizes a room's id, whatever it is called, except the ones with a name of their own", () => {
    expect(formatRoomName("cyber-security")).toBe("Cyber security");
    expect(formatRoomName("pm")).toBe("PM");
    expect(formatRoomName("constructor")).toBe("Constructor");
  });
});
