import { FOUNDER_DESK_PREFIX, type Occupant } from "@example-org/office-api";

import { ANONYMOUS_LOOK } from "./const";
import { visitorFigure } from "./visitor/visitor-figure";

/**
 * How an occupant's figure is drawn: as their person's agent file fixes it, as a visitor for an agent
 * without one or for a founder signed in to the office, so two founders look apart, or in the
 * anonymous look wearing the desk's colour for the desk prompts typed outside the office come from.
 */
export const figureOfOccupant = ({ id, kind, person }: Occupant, deskColor: string) => {
  if (person) {
    return { look: person.look, gender: person.gender };
  }
  if (kind === "agent" || id.startsWith(FOUNDER_DESK_PREFIX)) {
    return visitorFigure(id);
  }

  return { look: { ...ANONYMOUS_LOOK, top: deskColor }, gender: null };
};
