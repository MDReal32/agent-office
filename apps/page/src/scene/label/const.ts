import { POD_COLUMN_OFFSET } from "../const";
import type { LabelStyle } from "./types/label-style";

export const LABEL_FONT_FAMILY = "ui-sans-serif, system-ui, sans-serif";

/**
 * Labels are painted this many times larger than their CSS size, so they stay sharp when the camera
 * zooms in on them.
 */
export const LABEL_PIXEL_RATIO = 4;

export const LABEL_COLOR = {
  plate: "rgba(15, 23, 42, 0.85)",
  selectedPlate: "rgba(3, 105, 161, 0.92)",
  signPlate: "rgba(15, 23, 42, 0.8)",
  title: "#f1f5f9",
  caption: "#94a3b8",
  sign: "#e2e8f0",
  activity: "#fcd34d",
  refused: "#fca5a5"
} as const;

/**
 * How many world units one CSS pixel of a label takes, so a name is readable with the whole floor in
 * view: a short name is about as wide as a desk.
 */
export const DESK_LABEL_SCALE = 0.02;

/**
 * How much clear floor, in world units, is kept between the labels of two desks side by side.
 */
const DESK_LABEL_CLEARANCE = 0.12;

export const DESK_LABEL_STYLE: LabelStyle = {
  background: LABEL_COLOR.plate,
  paddingX: 7,
  paddingY: 5,
  lineGap: 3,
  radius: 8,
  maxWidth: Math.floor((2 * POD_COLUMN_OFFSET - DESK_LABEL_CLEARANCE) / DESK_LABEL_SCALE)
};

export const SELECTED_DESK_LABEL_STYLE: LabelStyle = {
  ...DESK_LABEL_STYLE,
  background: LABEL_COLOR.selectedPlate
};

export const SIGN_STYLE: LabelStyle = {
  background: LABEL_COLOR.signPlate,
  paddingX: 12,
  paddingY: 5,
  lineGap: 0,
  radius: 6
};

export const SIGN_SCALE = 0.022;

/**
 * A long line may break after any of these characters, so an id breaks into its words.
 */
export const LABEL_BREAK_AFTER = /[^-:_/\s]*[-:_/\s]+|[^-:_/\s]+/g;

/**
 * The font scales a long line tries, largest first, until it wraps into `LABEL_MAX_WRAPPED_LINES`
 * lines that each fit. A line that fits in none is wrapped at the smallest and cut off behind
 * `LABEL_ELLIPSIS` where it is still too wide.
 */
export const LABEL_FONT_SCALES = [1, 0.95, 0.9, 0.85, 0.8, 0.75, 0.7, 0.65];

export const LABEL_MAX_WRAPPED_LINES = 2;

export const LABEL_ELLIPSIS = "…";

/**
 * Where a sign and a desk label overlap, the person's name is drawn over the room's.
 */
export const LABEL_DRAW_ORDER = {
  sign: 10,
  desk: 20
} as const;

/**
 * Where a desk's label sits: its bottom edge just above the seated figure's head.
 */
export const DESK_LABEL_BOTTOM = 1.62;

/**
 * A room's sign hangs over its glass front, its bottom edge just above the partitions' top, so no
 * wall or frame cuts across it from any side.
 */
export const SIGN_BOTTOM = 2.35;
