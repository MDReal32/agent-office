import type { Room } from "@example-org/office-api";

import type { DeskStatus } from "../office-state/types/desk-status";

/**
 * Room ids whose name is not the id with its first letter capitalized.
 */
export const ROOM_NAME: Partial<Record<string, string>> = {
  ba: "BA",
  devops: "DevOps",
  pm: "PM",
  po: "PO",
  qa: "QA"
};

export const DESKS_PER_ROW = 3;

export const DESK_CELL_WIDTH = 3;

export const DESK_CELL_DEPTH = 3.2;

export const ROOM_PADDING = 0.8;

export const ROOM_GAP = 1.6;

export const ROOMS_PER_ROW = 4;

export const ROOM_WIDTH = DESKS_PER_ROW * DESK_CELL_WIDTH + 2 * ROOM_PADDING;

export const WALL_HEIGHT = 0.5;

export const WALL_THICKNESS = 0.12;

export const STATUS_COLOR: Record<DeskStatus, string> = {
  idle: "#64748b",
  working: "#f59e0b",
  done: "#22c55e",
  failed: "#ef4444"
};

export const PERSON_COLOR = "#38bdf8";

export const ROOM_FLOOR_COLOR: Record<Room["kind"], string> = {
  department: "#334155",
  founders: "#1e3a8a",
  lobby: "#3f3f46"
};

export const WALL_COLOR = "#64748b";

export const GROUND_COLOR = "#0b1120";

export const BACKGROUND_COLOR = "#020617";

/**
 * How steeply the camera looks down at the floor, in radians from the horizon.
 */
export const CAMERA_ELEVATION = (52 * Math.PI) / 180;

export const CAMERA_MARGIN = 1.08;
