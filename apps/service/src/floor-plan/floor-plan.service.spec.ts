import { describe, expect, it } from "vitest";

import { FloorPlanNotReadyException } from "./exceptions/floor-plan-not-ready.exception";
import { FloorPlanService } from "./floor-plan.service";
import { buildFloorPlan } from "./utils/build-floor-plan";

const furnishedService = () => {
  const service = new FloorPlanService();
  service.furnish(buildFloorPlan(["qa-e2e"], [{ department: "qa", role: "e2e" }], {}));

  return service;
};

describe("FloorPlanService", () => {
  it("is not ready until furnished", () => {
    expect(() => new FloorPlanService().current()).toThrow(FloorPlanNotReadyException);
  });

  it("finds an agent already on the plan", () => {
    expect(furnishedService().seat("qa-e2e")).toEqual({
      occupant: { id: "qa-e2e", kind: "agent", roomId: "qa", department: "qa", person: null },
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
});
