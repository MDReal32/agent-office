import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { formatDeskTitle } from "./format-desk-title";

const occupantOf = (id: string) => {
  const occupant = CAPTURED_FLOOR_PLAN.occupants.find(candidate => candidate.id === id);
  if (!occupant) {
    throw new Error(`no ${id} in the captured floor plan`);
  }

  return occupant;
};

describe("formatDeskTitle", () => {
  it("names the person at the desk", () => {
    expect(formatDeskTitle(occupantOf("po-proxy"))).toBe("Rashad");
    expect(formatDeskTitle(occupantOf("programming-backend"))).toBe("Orkhan");
  });

  it("keeps the desk's own name for anyone without a person", () => {
    expect(formatDeskTitle(occupantOf("Explore"))).toBe("Explore");
  });
});
