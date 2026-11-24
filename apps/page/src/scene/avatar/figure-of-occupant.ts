import type { Occupant } from "@example-org/office-api";

import { ANONYMOUS_LOOK } from "./const";
import { visitorFigure } from "./visitor/visitor-figure";

/**
 * How an occupant's figure is drawn: as their person's agent file fixes it, as a visitor for an agent
 * without one, or in the anonymous look wearing the desk's colour for the founder.
 */
export const figureOfOccupant = ({ id, kind, person }: Occupant, deskColor: string) => {
  if (person) {
    return { look: person.look, gender: person.gender };
  }
  if (kind === "agent") {
    return visitorFigure(id);
  }

  return { look: { ...ANONYMOUS_LOOK, top: deskColor }, gender: null };
};
