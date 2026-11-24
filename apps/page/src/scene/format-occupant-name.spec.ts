import { describe, expect, it } from "vitest";

import { formatOccupantName } from "./format-occupant-name";

describe("formatOccupantName", () => {
  it("names a department agent by its department and role, wherever it sits", () => {
    expect(
      formatOccupantName({ id: "pm-coordinator", kind: "agent", roomId: "management", department: "pm", person: null })
    ).toBe("PM coordinator");
    expect(
      formatOccupantName({ id: "devops-engineer", kind: "agent", roomId: "devops", department: "devops", person: null })
    ).toBe("DevOps engineer");
    expect(
      formatOccupantName({
        id: "cyber-security-reviewer",
        kind: "agent",
        roomId: "cyber-security",
        department: "cyber-security",
        person: null
      })
    ).toBe("Cyber security reviewer");
  });

  it("capitalizes the id of anyone outside a department", () => {
    expect(
      formatOccupantName({ id: "founder", kind: "person", roomId: "founders", department: null, person: null })
    ).toBe("Founder");
    expect(
      formatOccupantName({ id: "general-purpose", kind: "agent", roomId: "lobby", department: null, person: null })
    ).toBe("General purpose");
  });

  it("names a session's desk the Assistant", () => {
    expect(
      formatOccupantName({
        id: "session-464ad7ab",
        kind: "agent",
        roomId: "management",
        department: null,
        person: null
      })
    ).toBe("Assistant");
  });
});
