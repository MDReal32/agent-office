import { DESK_CELL_DEPTH, DESKS_PER_ROW, ROOM_PADDING } from "../const";

export const measureRoomDepth = (deskCount: number) =>
  Math.max(1, Math.ceil(deskCount / DESKS_PER_ROW)) * DESK_CELL_DEPTH + 2 * ROOM_PADDING;
