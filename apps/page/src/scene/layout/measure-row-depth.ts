import type { PlannedRoom } from "../types/planned-room";

export const measureRowDepth = (row: PlannedRoom[]) => Math.max(0, ...row.map(({ plan }) => plan.depth));
