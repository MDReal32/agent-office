import type { Occupant } from "@agent-office/api";

/**
 * What naming someone needs of an occupant, so a chat's author can be named without a desk.
 */
export type NamedOccupant = Pick<Occupant, "id" | "kind" | "department" | "person" | "coordination" | "repository">;
