import type { Person } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import type { FloorPlanLayout } from "../types/floor-plan-layout";
import type { WorkspaceAgent } from "../types/workspace-agent";
import { buildFloorPlan } from "./build-floor-plan";

const LAYOUT: FloorPlanLayout = {
  rooms: {
    management: ["pm", "po", "ba", "hr"],
    engineering: ["programming", "qa", "cyber-security", "docs"],
    systems: ["architect", "devops"]
  }
};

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

const COORDINATOR: WorkspaceAgent = { id: "pm-coordinator", department: "pm", person: null };

const agent = (id: string, department: string | null, person: Person | null = null) =>
  ({ id, department, person }) satisfies WorkspaceAgent;

describe("buildFloorPlan", () => {
  it("draws the workspace's rooms in order, an empty one too, then the founders' room and the lobby", () => {
    const { rooms } = buildFloorPlan({ rooms: { ...LAYOUT.rooms, lab: [] } }, COORDINATOR, []);

    expect(rooms).toEqual([
      { id: "management", kind: "department" },
      { id: "engineering", kind: "department" },
      { id: "systems", kind: "department" },
      { id: "lab", kind: "department" },
      { id: "founders", kind: "founders" },
      { id: "lobby", kind: "lobby" }
    ]);
  });

  it("seats each agent in the room that holds its department, keeping the department", () => {
    const { occupants } = buildFloorPlan(LAYOUT, COORDINATOR, [agent("po-proxy", "po"), agent("qa-e2e", "qa")]);

    expect(occupants).toContainEqual({
      id: "po-proxy",
      kind: "agent",
      roomId: "management",
      department: "po",
      person: null
    });
    expect(occupants).toContainEqual({
      id: "qa-e2e",
      kind: "agent",
      roomId: "engineering",
      department: "qa",
      person: null
    });
  });

  it("seats an agent in the lobby when no room holds its department, or it names none", () => {
    const { occupants } = buildFloorPlan(LAYOUT, COORDINATOR, [agent("counsel", "legal"), agent("helper", null)]);

    expect(occupants).toContainEqual({
      id: "counsel",
      kind: "agent",
      roomId: "lobby",
      department: "legal",
      person: null
    });
    expect(occupants).toContainEqual({ id: "helper", kind: "agent", roomId: "lobby", department: null, person: null });
  });

  it("always seats the coordinator first, once, and leaves the founders' room empty", () => {
    const plan = buildFloorPlan(LAYOUT, COORDINATOR, [agent("pm-coordinator", "qa"), agent("ba-assistant", "ba")]);

    expect(plan.occupants[0]).toEqual({
      id: "pm-coordinator",
      kind: "agent",
      roomId: "management",
      department: "pm",
      person: null
    });
    expect(plan.occupants.filter(({ id }) => id === "pm-coordinator")).toHaveLength(1);
    expect(plan.occupants.filter(({ roomId }) => roomId === "founders")).toEqual([]);
    expect(plan.coordinator).toBe("pm-coordinator");
  });

  it("seats a coordinator without a department in the lobby", () => {
    const { occupants } = buildFloorPlan(LAYOUT, { id: "lead", department: null, person: null }, []);

    expect(occupants).toEqual([{ id: "lead", kind: "agent", roomId: "lobby", department: null, person: null }]);
  });

  it("gives each agent and the coordinator the person they are played as", () => {
    const { occupants } = buildFloorPlan(LAYOUT, { ...COORDINATOR, person: AYSEL }, [
      agent("po-proxy", "po", RASHAD),
      agent("helper", null)
    ]);

    expect(occupants.find(({ id }) => id === "po-proxy")?.person).toEqual(RASHAD);
    expect(occupants.find(({ id }) => id === "pm-coordinator")?.person).toEqual(AYSEL);
    expect(occupants.find(({ id }) => id === "helper")?.person).toBeNull();
  });

  it("seats each department in a room together, in the order the room lists them", () => {
    const { occupants } = buildFloorPlan(LAYOUT, COORDINATOR, [
      agent("docs-writer", "docs"),
      agent("programming-backend", "programming"),
      agent("qa-e2e", "qa"),
      agent("programming-frontend", "programming")
    ]);

    expect(occupants.filter(({ roomId }) => roomId === "engineering").map(({ id }) => id)).toEqual([
      "programming-backend",
      "programming-frontend",
      "qa-e2e",
      "docs-writer"
    ]);
  });
});
