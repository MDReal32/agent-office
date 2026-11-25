import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { ANONYMOUS_LOOK } from "./const";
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
  it("draws a person exactly as their agent file fixes, whatever the desk's colour", () => {
    const pm = occupantOf("pm-coordinator");

    expect(figureOfOccupant(pm, "#f59e0b")).toEqual({ look: pm.person?.look, gender: pm.person?.gender });
  });

  it("draws one of Claude Code's own agents as its own visitor", () => {
    expect(figureOfOccupant(occupantOf("Explore"), "#f59e0b")).toEqual(BUILT_IN_VISITORS.Explore);
  });

  it("draws any other agent without a person as a visitor of its own, whatever the desk's colour", () => {
    const figure = figureOfOccupant(occupantOf("web-fetch"), "#f59e0b");

    expect(figure).toEqual(visitorFigure("web-fetch"));
    expect(figureOfOccupant(occupantOf("web-fetch"), "#22c55e")).toEqual(figure);
  });

  it("draws each founder signed in to the office as a visitor of their own", () => {
    const founder = {
      id: "founder-octocat",
      kind: "person",
      roomId: "founders",
      department: null,
      person: null
    } as const;

    expect(figureOfOccupant(founder, "#f59e0b")).toEqual(visitorFigure("founder-octocat"));
    expect(figureOfOccupant({ ...founder, id: "founder-root" }, "#f59e0b")).not.toEqual(
      visitorFigure("founder-octocat")
    );
  });

  it("draws the founder in the anonymous look, wearing the desk's colour", () => {
    expect(figureOfOccupant(occupantOf("founder"), "#f59e0b")).toEqual({
      look: { ...ANONYMOUS_LOOK, top: "#f59e0b" },
      gender: null
    });
  });
});
