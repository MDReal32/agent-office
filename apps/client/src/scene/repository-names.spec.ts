import type { Occupant } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { formatDeskCaption } from "./format-desk-caption";
import { formatDeskTitle } from "./format-desk-title";
import { formatOccupantName } from "./format-occupant-name";
import { formatRoomName } from "./format-room-name";

const REVIEWER: Occupant = {
  id: "example-shop:qa-reviewer",
  kind: "agent",
  roomId: "example-shop:quality",
  department: "qa",
  person: null,
  repository: "example-shop"
};

describe("the names of a repository's agents and rooms", () => {
  it("says whose an agent is where nothing else does", () => {
    expect(formatOccupantName(REVIEWER)).toBe("QA reviewer of example-shop");
    expect(formatOccupantName({ ...REVIEWER, id: "example-shop:hr-policy", department: null })).toBe(
      "HR policy of example-shop"
    );
  });

  it("leaves the repository to the sign at the desk", () => {
    expect(formatDeskTitle(REVIEWER)).toBe("reviewer");
    expect(formatDeskCaption(REVIEWER)).toBe("QA reviewer");
    expect(formatDeskCaption({ ...REVIEWER, roomId: "example-shop:qa" })).toBeNull();
  });

  it("names a repository's rooms after it", () => {
    expect(formatRoomName("example-shop:quality")).toBe("Example shop: Quality");
    expect(formatRoomName("example-shop:lobby")).toBe("Example shop");
  });
});
