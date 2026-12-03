import { describe, expect, it } from "vitest";

import { formatOccupantName } from "./format-occupant-name";

describe("formatOccupantName", () => {
  it("names a department agent by its department and role, wherever it sits", () => {
    expect(formatOccupantName({ id: "pm-coordinator", department: "pm" })).toBe("PM coordinator");
    expect(formatOccupantName({ id: "devops-engineer", department: "devops" })).toBe("DevOps engineer");
    expect(
      formatOccupantName({
        id: "cyber-security-reviewer",
        department: "cyber-security"
      })
    ).toBe("Cyber security reviewer");
  });

  it("shows a role made for a target with the target in brackets", () => {
    expect(formatOccupantName({ id: "ba-assistant--store", department: "ba" })).toBe("BA assistant (store)");
    expect(formatOccupantName({ id: "ba-assistant--admin-panel", department: "ba" })).toBe(
      "BA assistant (admin panel)"
    );
  });

  it("names HR's policy role", () => {
    expect(formatOccupantName({ id: "hr-policy", department: "hr" })).toBe("HR policy");
  });

  it("capitalizes the id of anyone outside a department", () => {
    expect(formatOccupantName({ id: "founder", department: null })).toBe("Founder");
    expect(formatOccupantName({ id: "general-purpose", department: null })).toBe("General purpose");
  });

  it("names a founder by the name they signed in as, as it is written", () => {
    expect(formatOccupantName({ id: "founder-MDReal32", department: null })).toBe("MDReal32");
    expect(formatOccupantName({ id: "founder-root", department: null })).toBe("root");
  });

  it("names a session's desk the Assistant", () => {
    expect(
      formatOccupantName({
        id: "session-464ad7ab",
        department: null
      })
    ).toBe("Assistant");
  });
});
