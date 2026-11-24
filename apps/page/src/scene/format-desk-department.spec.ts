import { describe, expect, it } from "vitest";

import { formatDeskDepartment } from "./format-desk-department";

describe("formatDeskDepartment", () => {
  it("names the department of a desk in a shared room", () => {
    expect(
      formatDeskDepartment({
        id: "pm-coordinator",
        kind: "agent",
        roomId: "management",
        department: "pm",
        person: null
      })
    ).toBe("PM");
  });

  it("names nothing where the room sign already does, or for someone outside a department", () => {
    expect(
      formatDeskDepartment({ id: "qa-e2e", kind: "agent", roomId: "qa", department: "qa", person: null })
    ).toBeNull();
    expect(
      formatDeskDepartment({ id: "founder", kind: "person", roomId: "founders", department: null, person: null })
    ).toBeNull();
  });
});
