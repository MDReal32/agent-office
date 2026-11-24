import { describe, expect, it } from "vitest";

import { createDeskState } from "../../office-state/create-desk-state";
import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { deskLabelLines } from "./desk-label-lines";

const deskOf = (id: string) => {
  const occupant = CAPTURED_FLOOR_PLAN.occupants.find(candidate => candidate.id === id);
  if (!occupant) {
    throw new Error(`no ${id} in the captured floor plan`);
  }

  return createDeskState(occupant);
};

describe("deskLabelLines", () => {
  it("shows a resting person's caption and name", () => {
    expect(deskLabelLines(deskOf("programming-backend")).map(({ text }) => text)).toEqual([
      "Programming backend",
      "Orkhan"
    ]);
  });

  it("adds the tool a working agent uses, or that it is thinking", () => {
    const desk = { ...deskOf("po-proxy"), status: "working" as const };

    expect(deskLabelLines({ ...desk, tool: "Read" }).map(({ text }) => text)).toEqual(["PO proxy", "Rashad", "Read"]);
    expect(deskLabelLines(desk).map(({ text }) => text)).toEqual(["PO proxy", "Rashad", "thinking"]);
  });

  it("adds the last refused tool, and shows anyone without a person by their name alone", () => {
    const desk = { ...deskOf("Explore"), refusedTool: "Bash" };

    expect(deskLabelLines(desk).map(({ text }) => text)).toEqual(["Explore", "refused Bash"]);
  });
});
