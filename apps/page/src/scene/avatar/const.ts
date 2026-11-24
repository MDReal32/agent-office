import type { PersonLook } from "@example-org/office-api";

/**
 * How anyone without a person in an agent file is drawn, such as Claude Code's own agents and the
 * founder; their top takes the desk's colour instead.
 */
export const ANONYMOUS_LOOK: Omit<PersonLook, "top"> = {
  skin: "#e2c3a6",
  hair: "short",
  hairColor: "#64748b",
  bottom: "#334155",
  glasses: false,
  beard: false
};

export const SHOE_COLOR = "#1f2937";

export const EYE_COLOR = "#111827";

export const GLASSES_COLOR = "#0f172a";

/**
 * A seated figure facing -z, sized to the swivel chair: its seat top is at 0.5, so the torso starts
 * there and the head sits above it.
 */
export const HEAD_CENTER: [number, number, number] = [0, 1.24, 0.04];

export const HEAD_RADIUS = 0.16;

export const HAIR_RADIUS = 0.172;

export const AVATAR_SIDES = [-1, 1] as const;

/**
 * `sphereGeometry` arguments for the cap of hair over the top of the head: smooth for most styles,
 * coarse and a little fuller for curly hair, which is drawn flat-shaded so its facets read as curls.
 */
export const SMOOTH_HAIR_CAP: [number, number, number, number, number, number, number] = [
  HAIR_RADIUS,
  24,
  12,
  0,
  Math.PI * 2,
  0,
  Math.PI * 0.5
];

export const CURLY_HAIR_CAP: [number, number, number, number, number, number, number] = [
  HAIR_RADIUS + 0.015,
  9,
  6,
  0,
  Math.PI * 2,
  0,
  Math.PI * 0.55
];

/**
 * Where round the head, in radians from the back, curly hair puts its extra curls: across the back
 * and down to the ears, never in front of the face.
 */
export const CURL_ANGLES = [-1.6, -0.8, 0, 0.8, 1.6];

/**
 * `sphereGeometry` arguments for a beard: the front of the bottom of a sphere just larger than the
 * head, from below the mouth's line down, so it covers the jaw and chin and leaves the face clear.
 */
export const BEARD: [number, number, number, number, number, number, number] = [
  HAIR_RADIUS,
  20,
  8,
  Math.PI * 1.08,
  Math.PI * 0.84,
  Math.PI * 0.62,
  Math.PI * 0.38
];

/**
 * A woman's torso is drawn a little narrower at the shoulders than a man's.
 */
export const TORSO_SCALE = {
  female: [0.86, 1, 0.9],
  male: [1, 1, 1]
} as const;
