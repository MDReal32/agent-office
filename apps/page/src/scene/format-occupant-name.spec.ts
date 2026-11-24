import { describe, expect, it } from "vitest";

import { formatOccupantName } from "./format-occupant-name";

describe("formatOccupantName", () => {
  it("names a department agent by its department and role", () => {
    expect(formatOccupantName({ id: "pm-coordinator", kind: "agent", roomId: "pm" })).toBe("PM coordinator");
    expect(formatOccupantName({ id: "devops-engineer", kind: "agent", roomId: "devops" })).toBe("DevOps engineer");
    expect(formatOccupantName({ id: "cyber-security-reviewer", kind: "agent", roomId: "cyber-security" })).toBe(
      "Cyber security reviewer"
    );
  });

  it("capitalizes the id of anyone outside a department", () => {
    expect(formatOccupantName({ id: "founder", kind: "person", roomId: "founders" })).toBe("Founder");
    expect(formatOccupantName({ id: "general-purpose", kind: "agent", roomId: "lobby" })).toBe("General purpose");
  });
});
