import type { Person } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { PM_OCCUPANT, ROOT_FOUNDER_OCCUPANT } from "../const";
import { buildFloorPlan } from "./build-floor-plan";

const departmentRoles = [
  { department: "ba", role: "assistant", target: null },
  { department: "pm", role: "coordinator", target: null },
  { department: "po", role: "proxy", target: null },
  { department: "programming", role: "backend", target: null },
  { department: "cyber-security", role: "reviewer", target: null }
];

const RASHAD: Person = {
  name: "Rashad",
  gender: "male",
  look: {
    skin: "#c98e64",
    hair: "short",
    hairColor: "#1c1410",
    top: "#0f766e",
    bottom: "#1e293b",
    glasses: false,
    beard: true
  }
};

const AYSEL: Person = { ...RASHAD, name: "Aysel", gender: "female" };

describe("buildFloorPlan", () => {
  it("seats the departments in the shared management, engineering and systems rooms, then the founders' room and the lobby", () => {
    const roles = [
      ...departmentRoles,
      { department: "devops", role: "engineer", target: null },
      { department: "architect", role: "gate", target: null }
    ];
    const { rooms } = buildFloorPlan([], roles, {});

    expect(rooms.map(({ id }) => id)).toEqual(["management", "engineering", "systems", "founders", "lobby"]);
  });

  it("gives a department without a shared room a room of its own", () => {
    const { rooms } = buildFloorPlan([], [{ department: "legal", role: "counsel", target: null }], {});

    expect(rooms.map(({ id }) => id)).toEqual(["legal", "founders", "lobby"]);
  });

  it("seats PO and BA in management beside PM, keeping their departments", () => {
    const { occupants } = buildFloorPlan(["ba-assistant", "po-proxy"], departmentRoles, {});

    expect(occupants).toContainEqual({
      id: "ba-assistant",
      kind: "agent",
      roomId: "management",
      department: "ba",
      person: null
    });
    expect(occupants).toContainEqual({
      id: "po-proxy",
      kind: "agent",
      roomId: "management",
      department: "po",
      person: null
    });
    expect(PM_OCCUPANT.roomId).toBe("management");
  });

  it("seats programming and cyber security in engineering, keeping their departments", () => {
    const { occupants } = buildFloorPlan(["programming-backend", "cyber-security-reviewer"], departmentRoles, {});

    expect(occupants).toContainEqual({
      id: "programming-backend",
      kind: "agent",
      roomId: "engineering",
      department: "programming",
      person: null
    });
    expect(occupants).toContainEqual({
      id: "cyber-security-reviewer",
      kind: "agent",
      roomId: "engineering",
      department: "cyber-security",
      person: null
    });
  });

  it("seats HR in management, after BA", () => {
    const roles = [...departmentRoles, { department: "hr", role: "policy", target: null }];
    const { occupants } = buildFloorPlan(["hr-policy", "ba-assistant", "programming-backend"], roles, {});

    expect(occupants).toContainEqual({
      id: "hr-policy",
      kind: "agent",
      roomId: "management",
      department: "hr",
      person: null
    });
    expect(occupants.map(({ id }) => id).filter(id => id !== PM_OCCUPANT.id)).toEqual([
      "founder-root",
      "ba-assistant",
      "hr-policy",
      "programming-backend"
    ]);
  });

  it("seats a target version in its department's room like the base role", () => {
    const roles = [...departmentRoles, { department: "ba", role: "assistant", target: "store" }];
    const { occupants } = buildFloorPlan(["ba-assistant--store"], roles, {});

    expect(occupants).toContainEqual({
      id: "ba-assistant--store",
      kind: "agent",
      roomId: "management",
      department: "ba",
      person: null
    });
  });

  it("seats an agent that matches no role in the lobby", () => {
    const { occupants } = buildFloorPlan(["Explore"], departmentRoles, {});

    expect(occupants).toContainEqual({ id: "Explore", kind: "agent", roomId: "lobby", department: null, person: null });
  });

  it("always seats PM's coordinator and the root account's desk, once each", () => {
    const { occupants } = buildFloorPlan(["pm-coordinator"], departmentRoles, {});

    expect(occupants.filter(({ id }) => id === PM_OCCUPANT.id)).toEqual([PM_OCCUPANT]);
    expect(occupants).toContainEqual(ROOT_FOUNDER_OCCUPANT);
  });

  it("gives each agent and PM's coordinator the person they are played as", () => {
    const people = { "po-proxy": RASHAD, "pm-coordinator": AYSEL };
    const { occupants } = buildFloorPlan(["po-proxy", "Explore"], departmentRoles, people);

    expect(occupants.find(({ id }) => id === "po-proxy")?.person).toEqual(RASHAD);
    expect(occupants.find(({ id }) => id === PM_OCCUPANT.id)?.person).toEqual(AYSEL);
    expect(occupants.find(({ id }) => id === "Explore")?.person).toBeNull();
  });

  it("seats each department in engineering together, the programmers first", () => {
    const roles = [
      { department: "docs", role: "writer", target: null },
      { department: "programming", role: "backend", target: null },
      { department: "qa", role: "e2e", target: null },
      { department: "programming", role: "frontend", target: null }
    ];
    const { occupants } = buildFloorPlan(
      ["docs-writer", "programming-backend", "qa-e2e", "programming-frontend"],
      roles,
      {}
    );

    expect(occupants.filter(({ roomId }) => roomId === "engineering").map(({ id }) => id)).toEqual([
      "programming-backend",
      "programming-frontend",
      "qa-e2e",
      "docs-writer"
    ]);
  });
});
