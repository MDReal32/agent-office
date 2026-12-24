import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { figureOfOccupant } from "./figure-of-occupant";
import { BUILT_IN_VISITORS } from "./visitor/const";
import { visitorFigure } from "./visitor/visitor-figure";

const occupantOf = (id: string) => {
  const occupant = CAPTURED_FLOOR_PLAN.occupants.find(candidate => candidate.id === id);
  if (!occupant) {
    throw new Error(`no ${id} in the captured floor plan`);
  }

  return occupant;
};

describe("figureOfOccupant", () => {
  it("draws a person exactly as their agent file fixes", () => {
    const pm = occupantOf("pm-coordinator");

    expect(figureOfOccupant(pm)).toEqual({ look: pm.person?.look, gender: pm.person?.gender });
  });

  it("draws one of Claude Code's own agents as its own visitor", () => {
    expect(figureOfOccupant(occupantOf("Explore"))).toEqual(BUILT_IN_VISITORS.get("Explore"));
  });

  it("draws any other agent without a person as a visitor of its own", () => {
    const figure = figureOfOccupant(occupantOf("web-fetch"));

    expect(figure).toEqual(visitorFigure("web-fetch"));
  });

  it("draws each founder signed in to the office as a visitor of their own", () => {
    const founder = {
      id: "founder-octocat",
      kind: "person",
      roomId: "founders",
      department: null,
      person: null
    } as const;

    expect(figureOfOccupant(founder)).toEqual(visitorFigure("founder-octocat"));
    expect(figureOfOccupant({ ...founder, id: "founder-root" })).not.toEqual(visitorFigure("founder-octocat"));
  });
});
