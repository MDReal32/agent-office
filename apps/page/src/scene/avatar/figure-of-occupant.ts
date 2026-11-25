import type { Occupant } from "@example-org/office-api";

import { visitorFigure } from "./visitor/visitor-figure";

/**
 * How an occupant's figure is drawn: as their person's agent file fixes it, or otherwise as a visitor
 * of their own, picked by their id, which is how an agent without a person and every founder are
 * drawn, so two founders look apart.
 */
export const figureOfOccupant = ({ id, person }: Occupant) =>
  person ? { look: person.look, gender: person.gender } : visitorFigure(id);
