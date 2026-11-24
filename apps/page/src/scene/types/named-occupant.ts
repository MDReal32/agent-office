import type { Occupant } from "@example-org/office-api";

/**
 * What naming someone needs of an occupant, so a session's author can be named without a desk.
 */
export type NamedOccupant = Pick<Occupant, "id" | "kind" | "department" | "person">;
