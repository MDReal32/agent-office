import type { PersonLook } from "@example-org/office-api";

export const RECEPTION_PALETTE = {
  counterFront: "#8a5a3b",
  counterStripe: "#0f766e",
  stone: "#f1efe9",
  featureWall: "#6b4a2f",
  logo: "#0f766e",
  logoText: "#f5f5f4",
  mat: "#3f3f46",
  armchair: "#b45309",
  rug: "#d6cfc2"
} as const;

/**
 * The receptionist is part of the furniture, not an occupant: nobody plays them, so they have no
 * desk label and never work.
 */
export const RECEPTIONIST_LOOK: PersonLook = {
  skin: "#e0ac84",
  hair: "bun",
  hairColor: "#2b1a12",
  top: "#0f766e",
  bottom: "#1f2937",
  glasses: false,
  beard: false
};

/**
 * The walk from the entrance to the hall that the reception keeps clear, as a half-width either side
 * of its centre line.
 */
export const WALKWAY_HALF_WIDTH = 1.1;

/**
 * The counter is as long as the floor beside the walk allows, between these two lengths.
 */
export const COUNTER_MIN_LENGTH = 1.5;

export const COUNTER_MAX_LENGTH = 2.6;

/**
 * How far behind the counter's front the logo wall stands, with room for the receptionist's chair.
 */
export const LOGO_WALL_OFFSET = 1.4;

/**
 * Where the reception's furniture is centred along the walk, a little towards the hall from the
 * middle, so visitors pass the entrance mat before they reach it.
 */
export const RECEPTION_CENTER_Z = 0.5;
