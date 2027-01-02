import type { TowerRole } from "./tower-role";

/**
 * What stands on a city block: the office itself, the parking lot across the street from it, or
 * neighbouring buildings of a height band.
 */
export type BlockRole = "site" | "parking" | TowerRole;
