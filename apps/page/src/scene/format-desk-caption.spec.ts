import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { formatDeskCaption } from "./format-desk-caption";

const occupantOf = (id: string) => {
  const occupant = CAPTURED_FLOOR_PLAN.occupants.find(candidate => candidate.id === id);
  if (!occupant) {
    throw new Error(`no ${id} in the captured floor plan`);
  }

  return occupant;
};

describe("formatDeskCaption", () => {
  it("puts the department and the role above a person in a shared room", () => {
    expect(formatDeskCaption(occupantOf("po-proxy"))).toBe("PO proxy");
    expect(formatDeskCaption(occupantOf("programming-backend"))).toBe("Programming backend");
    expect(formatDeskCaption(occupantOf("qa-e2e"))).toBe("QA e2e");
  });

  it("puts the department and the role above everyone in the systems room", () => {
    expect(formatDeskCaption(occupantOf("devops-engineer"))).toBe("DevOps engineer");
    expect(formatDeskCaption(occupantOf("architect-gate"))).toBe("Architect gate");
  });

  it("puts only the role above a person in their department's own room", () => {
    expect(formatDeskCaption({ ...occupantOf("devops-engineer"), roomId: "devops" })).toBe("engineer");
  });

  it("puts nothing above anyone without a person outside a shared room", () => {
    expect(formatDeskCaption(occupantOf("Explore"))).toBeNull();
  });
});
