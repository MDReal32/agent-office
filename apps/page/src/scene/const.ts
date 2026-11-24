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

/**
 * The gap between two rooms, which is the hallway between them.
 */
export const ROOM_GAP = 2.4;

export const ROOMS_PER_ROW = 4;

export const ROOM_WIDTH = DESKS_PER_ROW * DESK_CELL_WIDTH + 2 * ROOM_PADDING;

export const WALL_HEIGHT = 1;

export const WALL_THICKNESS = 0.12;

export const DOOR_WIDTH = 1.6;

/**
 * How far the building's outer walls stand from the outermost rooms, which leaves a hallway all round.
 */
export const BUILDING_MARGIN = 2.4;

export const EXTERIOR_WALL_HEIGHT = 2.6;

/**
 * The front wall is cut down to a sill so the camera, which looks in from the front, sees over it.
 */
export const FRONT_WALL_HEIGHT = 0.6;

export const ENTRANCE_WIDTH = 4;

export const WINDOW_WIDTH = 2.2;

export const WINDOW_BOTTOM = 0.8;

export const WINDOW_TOP = 2.2;

/**
 * How far the plaza and its trees reach past the building on every side.
 */
export const PLAZA_MARGIN = 6;

export const TREE_SPACING = 7;

export const STATUS_COLOR: Record<DeskStatus, string> = {
  idle: "#64748b",
  working: "#f59e0b",
  done: "#22c55e",
  failed: "#ef4444"
};

export const PERSON_COLOR = "#38bdf8";

export const ROOM_FLOOR_COLOR: Record<Room["kind"], string> = {
  department: "#8fa3bf",
  founders: "#b98b5e",
  lobby: "#e7e2d8"
};

export const PALETTE = {
  sky: "#b7cfe4",
  grass: "#6f9460",
  plaza: "#c9cdd2",
  hallway: "#ece8e1",
  wall: "#f5f5f4",
  wallTrim: "#a8a29e",
  exterior: "#d6d3d1",
  windowFrame: "#57534e",
  glass: "#a5d0f0",
  deskTop: "#c79f74",
  deskLeg: "#3f3f46",
  chair: "#27272a",
  monitor: "#18181b",
  pot: "#a8613b",
  leaf: "#4d7c3a",
  trunk: "#6b4a2f",
  sofa: "#5b6b8c",
  counter: "#e7e5e4",
  rug: "#c2410c"
} as const;

/**
 * How steeply the camera looks down at the floor, in radians from the horizon.
 */
export const CAMERA_ELEVATION = (52 * Math.PI) / 180;

export const CAMERA_MARGIN = 1.08;
