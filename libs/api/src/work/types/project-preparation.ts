import type { PreparationState } from "./preparation-state";

/**
 * How far a project is made ready for the office, with what was done or what it waits for.
 */
export interface ProjectPreparation {
  state: PreparationState;
  note: string;
}
