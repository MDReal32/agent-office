import type { Person } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { FloorPlanNotReadyException } from "./exceptions/floor-plan-not-ready.exception";
import { FloorPlanService } from "./floor-plan.service";
import type { FloorPlanLayout } from "./types/floor-plan-layout";
import { buildFloorPlan } from "./utils/build-floor-plan";

const LAYOUT: FloorPlanLayout = { rooms: { management: ["pm"], engineering: ["qa"] } };

const COORDINATOR = { id: "pm-coordinator", department: "pm", person: null };

const QA = { id: "qa-e2e", department: "qa", person: null };

const furnishedService = () => {
  const service = new FloorPlanService();
  service.furnish(buildFloorPlan(LAYOUT, COORDINATOR, [QA]));

  return service;
};

describe("FloorPlanService", () => {
  it("is not ready until furnished", () => {
    expect(() => new FloorPlanService().current()).toThrow(FloorPlanNotReadyException);
  });

  it("finds an agent already on the plan", () => {
    expect(furnishedService().seat("qa-e2e")).toEqual({
      occupant: { id: "qa-e2e", kind: "agent", roomId: "engineering", department: "qa", person: null },
      arrived: false
    });
  });

  it("gives an unknown agent a lobby desk once, and keeps it there", () => {
    const service = furnishedService();

    expect(service.seat("some-plugin-agent")).toEqual({
      occupant: { id: "some-plugin-agent", kind: "agent", roomId: "lobby", department: null, person: null },
      arrived: true
    });
    expect(service.seat("some-plugin-agent").arrived).toBe(false);
    expect(service.current().occupants.filter(({ id }) => id === "some-plugin-agent")).toHaveLength(1);
  });

  it("seats each founder at a desk of their own in the founders' room, once", () => {
    const service = furnishedService();

    expect(service.seatFounder("founder-octocat")).toEqual({
      occupant: { id: "founder-octocat", kind: "person", roomId: "founders", department: null, person: null },
      arrived: true
    });
    expect(service.seatFounder("founder-octocat").arrived).toBe(false);
    expect(service.seatFounder("founder-hubot").arrived).toBe(true);
    expect(
      service
        .current()
        .occupants.filter(({ roomId }) => roomId === "founders")
        .map(({ id }) => id)
    ).toEqual(["founder-octocat", "founder-hubot"]);
  });

  it("keeps who is present apart from who has a desk", () => {
    const service = furnishedService();
    service.seatFounder("founder-octocat");

    service.setPresent("founder-octocat", true);
    service.setPresent("founder-hubot", true);
    service.setPresent("founder-octocat", true);
    expect(service.current().present).toEqual(["founder-hubot", "founder-octocat"]);

    service.setPresent("founder-octocat", false);
    expect(service.current().present).toEqual(["founder-hubot"]);
    expect(service.current().occupants.map(({ id }) => id)).toContain("founder-octocat");
  });

  it("seats a session at a desk of its own in the coordinator's room, played by the assistant", () => {
    const assistant: Person = {
      name: "Nurlan",
      gender: "male",
      look: {
        skin: "#d8a47f",
        hair: "curly",
        hairColor: "#2b1b12",
        top: "#d97757",
        bottom: "#334155",
        glasses: false,
        beard: false
      }
    };
    const service = new FloorPlanService();
    service.furnish(buildFloorPlan(LAYOUT, COORDINATOR, [], assistant));

    expect(service.seatSession("session-464ad7ab")).toEqual({
      occupant: { id: "session-464ad7ab", kind: "agent", roomId: "management", department: null, person: assistant },
      arrived: true
    });
    expect(service.seatSession("session-464ad7ab").arrived).toBe(false);
  });

  it("swaps in the workspace's new rooms and agents, keeping everyone seated since and who is present", () => {
    const service = furnishedService();
    service.seatFounder("founder-octocat");
    service.seat("some-plugin-agent");
    service.setPresent("founder-octocat", true);

    service.refurnish(
      buildFloorPlan({ rooms: { ...LAYOUT.rooms, lab: ["research"] } }, COORDINATOR, [
        { id: "researcher", department: "research", person: null }
      ])
    );

    expect(service.current().rooms.map(({ id }) => id)).toEqual([
      "management",
      "engineering",
      "lab",
      "founders",
      "lobby"
    ]);
    expect(service.current().occupants.map(({ id }) => id)).toEqual([
      "pm-coordinator",
      "researcher",
      "founder-octocat",
      "some-plugin-agent"
    ]);
    expect(service.current().present).toEqual(["founder-octocat"]);
  });

  it("drops an agent the workspace removed, and seats it in the lobby again only when it works", () => {
    const service = furnishedService();

    service.refurnish(buildFloorPlan(LAYOUT, COORDINATOR, []));
    expect(service.current().occupants.map(({ id }) => id)).toEqual(["pm-coordinator"]);

    service.refurnish(buildFloorPlan(LAYOUT, COORDINATOR, [QA]));
    expect(service.current().occupants.map(({ id }) => id)).toEqual(["pm-coordinator", "qa-e2e"]);
  });
});
