import type { Room } from "@example-org/office-api";

import type { DeskStatus } from "../office-state/types/desk-status";
import type { FacilityKind } from "./types/facility-kind";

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

/**
 * A pod is up to four desks pushed together, two pairs facing each other with their monitors back to
 * back, as in an open-plan office. This is the floor one pod takes with room to walk round it.
 */
export const POD_WIDTH = 4.6;

export const POD_DEPTH = 4.4;

export const SEATS_PER_POD = 4;

export const PODS_ACROSS = 2;

/**
 * How far a pod's two columns of desks sit from its centre line, and how far each desk's chair side
 * sits from the line where facing desks meet.
 */
export const POD_COLUMN_OFFSET = 1;

export const POD_ROW_OFFSET = 0.8;

export const ROOM_PADDING = 0.8;

/**
 * The hall that runs through the middle of the floor, with rooms on both sides opening onto it.
 */
export const HALL_WIDTH = 4.4;

export const WALL_HEIGHT = 1;

export const WALL_THICKNESS = 0.12;

export const DOOR_WIDTH = 1.6;

/**
 * How far a door stands from the corner of its wall nearest the entrance.
 */
export const DOOR_CORNER_INSET = 0.5;

/**
 * How far the building's outer walls stand from the rooms, which run right up to them.
 */
export const BUILDING_MARGIN = 0.1;

export const EXTERIOR_WALL_HEIGHT = 2.6;

/**
 * The front wall is cut down to a sill so the camera, which looks in from the front, sees over it.
 */
export const FRONT_WALL_HEIGHT = 0.6;

export const ENTRANCE_WIDTH = 4;

/**
 * The narrowest each shared space may be. Every space in a row widens by the same amount to fill it,
 * so both rows reach the outer walls. The reception, which the entrance opens into, is at least as
 * wide as the entrance with a little floor either side.
 */
export const FACILITY_MIN_WIDTH: Record<FacilityKind, number> = {
  meeting: 6.2,
  kitchen: 6.2,
  restrooms: 4.2,
  reception: ENTRANCE_WIDTH + 2
};

/**
 * The shared spaces left without a wall on the hall side.
 */
export const OPEN_FACILITIES: ReadonlySet<FacilityKind> = new Set(["kitchen", "reception"]);

/**
 * How wide one restroom stall is; a wider restroom holds more of them.
 */
export const STALL_WIDTH = 1.4;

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

export const FACILITY_FLOOR_COLOR: Record<FacilityKind, string> = {
  meeting: "#9aa7b8",
  kitchen: "#d9cfc1",
  restrooms: "#dfe6ea",
  reception: "#e7e2d8"
};

/**
 * The sign by each shared space's door. The reception has no sign: the entrance names it.
 */
export const FACILITY_NAME: Record<Exclude<FacilityKind, "reception">, string> = {
  meeting: "Meeting room",
  kitchen: "Kitchen",
  restrooms: "Restrooms"
};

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
  rug: "#c2410c",
  screen: "#1e293b",
  fridge: "#e4e4e7",
  tile: "#f8fafc"
} as const;

/**
 * How steeply the camera looks down at the floor, in radians from the horizon.
 */
export const CAMERA_ELEVATION = (52 * Math.PI) / 180;

export const CAMERA_MARGIN = 1.08;
