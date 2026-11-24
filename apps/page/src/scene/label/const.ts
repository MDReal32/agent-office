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

export const DESK_LABEL_STYLE: LabelStyle = {
  background: LABEL_COLOR.plate,
  paddingX: 10,
  paddingY: 5,
  lineGap: 3,
  radius: 8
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

/**
 * How many world units one CSS pixel of a label takes, so a name is readable with the whole floor in
 * view: a short name is about as wide as a desk.
 */
export const DESK_LABEL_SCALE = 0.02;

export const SIGN_SCALE = 0.022;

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
