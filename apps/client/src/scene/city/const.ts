import type { TowerRole } from "./types/tower-role";

/**
 * The office stands on its own city block: a paved plaza `PLAZA_MARGIN` deep round the building, then a
 * sidewalk, then the streets that part it from the blocks around it.
 */
export const PLAZA_MARGIN = 6;

export const SIDEWALK_WIDTH = 3;

export const STREET_WIDTH = 10;

/**
 * How many blocks the city reaches out from the office's block in every direction.
 */
export const BLOCKS_OUT = 2;

/**
 * How far a neighbouring building stands back from its block's edge, and from the building beside it.
 */
export const LOT_SETBACK = 3;

export const LOT_GAP = 2;

export const STOREY_HEIGHT = 3.2;

/**
 * How tall the buildings on each kind of block may be: low across the street in front, where they
 * would hide the office from the camera, and tallest behind it.
 */
export const TOWER_HEIGHT_RANGE: Record<TowerRole, readonly [number, number]> = {
  low: [4, 8],
  mid: [8, 17],
  tall: [13, 32]
};

/**
 * Street lamps and trees stand along the office block's sidewalk, taking turns, about this far apart.
 */
export const CURBSIDE_SPACING = 7;

export const CURBSIDE_INSET = 0.9;

export const PARKING_BAY_WIDTH = 2.7;

export const PARKING_BAY_DEPTH = 5.2;

export const PARKING_AISLE = 6.5;

export const CROSSWALK_STRIPES = 9;

export const FACADE_COLORS = ["#d6cfc4", "#b8b2a7", "#9c6b55", "#c9c4bc", "#8d99a6", "#e3ddd2"] as const;

export const CAR_COLORS = ["#e5e7eb", "#1f2937", "#991b1b", "#1e3a8a", "#6b7280", "#f5f5f4", "#0f172a"] as const;

export const CITY_PALETTE = {
  asphalt: "#3d3f44",
  sidewalk: "#bdb9b1",
  paving: "#d6d2ca",
  path: "#a8a39a",
  marking: "#ecebe6",
  lotAsphalt: "#4a4c52",
  window: "#3b4a5c",
  glassTower: "#4b6178",
  roof: "#6b6760",
  rooftopUnit: "#a8a29e",
  lampPost: "#3f3f46",
  lampLight: "#fff7d6",
  pit: "#5b4a3a",
  hedge: "#3f6b35",
  planter: "#9a948a",
  tyre: "#18181b",
  carGlass: "#1e293b"
} as const;
