import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { ANONYMOUS_LOOK } from "./const";
import { lookOfOccupant } from "./look-of-occupant";

describe("lookOfOccupant", () => {
  it("draws a person exactly as their agent file fixes, whatever the desk's colour", () => {
    const pm = CAPTURED_FLOOR_PLAN.occupants.find(({ id }) => id === "pm-coordinator");

    expect(pm?.person).not.toBeNull();
    expect(pm && lookOfOccupant(pm, "#f59e0b")).toEqual(pm?.person?.look);
  });

  it("draws anyone without a person in the anonymous look, wearing the desk's colour", () => {
    const explore = CAPTURED_FLOOR_PLAN.occupants.find(({ id }) => id === "Explore");

    expect(explore && lookOfOccupant(explore, "#f59e0b")).toEqual({ ...ANONYMOUS_LOOK, top: "#f59e0b" });
  });
});
