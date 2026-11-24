import type { PlannedRoom } from "../types/planned-room";

export const measureRow = (row: PlannedRoom[]) => row.reduce((sum, { plan }) => sum + plan.width, 0);
