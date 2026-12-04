import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { formatPersonName } from "./format-person-name";

const occupantOf = (id: string) => {
  const occupant = CAPTURED_FLOOR_PLAN.occupants.find(candidate => candidate.id === id);
  if (!occupant) {
    throw new Error(`no ${id} in the captured floor plan`);
  }

  return occupant;
};

describe("formatPersonName", () => {
  it("names the person an occupant is played as", () => {
    expect(formatPersonName(occupantOf("pm-coordinator"))).toBe("Aysel");
  });

  it("names the occupant itself for anyone without a person", () => {
    expect(formatPersonName(occupantOf("founder-root"))).toBe("root");
  });
});
