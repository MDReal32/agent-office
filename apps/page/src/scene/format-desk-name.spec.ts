import { describe, expect, it } from "vitest";

import { formatDeskName } from "./format-desk-name";

describe("formatDeskName", () => {
  it("shows only the role for a department agent", () => {
    expect(
      formatDeskName({
        id: "programming-backend",
        kind: "agent",
        roomId: "programming",
        department: "programming",
        person: null
      })
    ).toBe("backend");
    expect(
      formatDeskName({ id: "po-proxy", kind: "agent", roomId: "management", department: "po", person: null })
    ).toBe("proxy");
  });

  it("adds a target version's target in brackets, its hyphens as spaces", () => {
    expect(
      formatDeskName({ id: "ba-assistant--store", kind: "agent", roomId: "management", department: "ba", person: null })
    ).toBe("assistant (store)");
    expect(
      formatDeskName({
        id: "ba-assistant--admin-panel",
        kind: "agent",
        roomId: "management",
        department: "ba",
        person: null
      })
    ).toBe("assistant (admin panel)");
  });

  it("shows the whole id for anyone else", () => {
    expect(formatDeskName({ id: "Explore", kind: "agent", roomId: "lobby", department: null, person: null })).toBe(
      "Explore"
    );
  });

  it("shows the name a founder signed in as at their desk", () => {
    expect(
      formatDeskName({ id: "founder-octocat", kind: "person", roomId: "founders", department: null, person: null })
    ).toBe("octocat");
  });

  it("shows the assistant's role at a session's desk", () => {
    expect(
      formatDeskName({ id: "session-464ad7ab", kind: "agent", roomId: "management", department: null, person: null })
    ).toBe("assistant");
  });
});
