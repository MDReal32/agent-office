import { ROOM_GAP } from "../const";
import type { PlannedRoom } from "../types/planned-room";

export const measureRow = (row: PlannedRoom[]) =>
  row.reduce((sum, { plan }) => sum + plan.width, 0) + Math.max(0, row.length - 1) * ROOM_GAP;
