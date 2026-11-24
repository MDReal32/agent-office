import { describe, expect, it } from "vitest";

import { FOUNDER_OCCUPANT, PM_OCCUPANT } from "../const";
import { buildFloorPlan } from "./build-floor-plan";

const departmentRoles = [
  { department: "ba", role: "assistant" },
  { department: "pm", role: "coordinator" },
  { department: "po", role: "proxy" },
  { department: "programming", role: "backend" },
  { department: "cyber-security", role: "reviewer" }
];

describe("buildFloorPlan", () => {
  it("gives each department a room, PM, PO and BA one between them, then the founders' room and the lobby", () => {
    const { rooms } = buildFloorPlan([], departmentRoles);

    expect(rooms.map(({ id }) => id)).toEqual(["management", "programming", "cyber-security", "founders", "lobby"]);
  });

  it("seats PO and BA in management beside PM, keeping their departments", () => {
    const { occupants } = buildFloorPlan(["ba-assistant", "po-proxy"], departmentRoles);

    expect(occupants).toContainEqual({ id: "ba-assistant", kind: "agent", roomId: "management", department: "ba" });
    expect(occupants).toContainEqual({ id: "po-proxy", kind: "agent", roomId: "management", department: "po" });
    expect(PM_OCCUPANT.roomId).toBe("management");
  });

  it("seats each department agent in its department, a hyphenated department included", () => {
    const { occupants } = buildFloorPlan(["programming-backend", "cyber-security-reviewer"], departmentRoles);

    expect(occupants).toContainEqual({
      id: "programming-backend",
      kind: "agent",
      roomId: "programming",
      department: "programming"
    });
    expect(occupants).toContainEqual({
      id: "cyber-security-reviewer",
      kind: "agent",
      roomId: "cyber-security",
      department: "cyber-security"
    });
  });

  it("seats an agent that matches no role in the lobby", () => {
    const { occupants } = buildFloorPlan(["Explore"], departmentRoles);

    expect(occupants).toContainEqual({ id: "Explore", kind: "agent", roomId: "lobby", department: null });
  });

  it("always seats PM's coordinator and the founder, once each", () => {
    const { occupants } = buildFloorPlan(["pm-coordinator"], departmentRoles);

    expect(occupants.filter(({ id }) => id === PM_OCCUPANT.id)).toEqual([PM_OCCUPANT]);
    expect(occupants).toContainEqual(FOUNDER_OCCUPANT);
  });
});
