import type { Person } from "@agent-office/api";

/**
 * How a lobby visitor is drawn: an agent without an agent file of the office's own, so with no name
 * of a person, only a figure.
 */
export type VisitorFigure = Pick<Person, "gender" | "look">;
