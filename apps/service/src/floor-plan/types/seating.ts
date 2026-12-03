import type { Occupant } from "@example-org/office-api";

/**
 * `arrived` is true when the agent had no desk yet and was just given one in the lobby.
 */
export interface Seating {
  occupant: Occupant;
  arrived: boolean;
}
