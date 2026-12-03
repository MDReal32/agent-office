import type { Room } from "@example-org/office-api";

import { POD_DEPTH, POD_WIDTH, PODS_ACROSS, ROOM_PADDING, SEATS_PER_POD } from "../const";
import type { RoomPlan } from "../types/room-plan";
import { arrangePod } from "./arrange-pod";
import { cellCentre } from "./cell-centre";
import { splitEvenly } from "./split-evenly";

/**
 * Sizes a room for its people: one pod per four seats, people spread evenly across the pods, pods two
 * abreast. The founders' room keeps one more pod's floor for a lounge.
 */
export const planRoom = (room: Room, seatCount: number) => {
  const pods = Math.max(1, Math.ceil(seatCount / SEATS_PER_POD));
  const cells = pods + (room.kind === "founders" ? 1 : 0);
  const across = Math.min(cells, PODS_ACROSS);
  const rows = Math.ceil(cells / across);
  const width = across * POD_WIDTH + 2 * ROOM_PADDING;
  const depth = rows * POD_DEPTH + 2 * ROOM_PADDING;
  const seats = splitEvenly(seatCount, pods).flatMap((count, pod) => arrangePod(count, cellCentre(pod, across, rows)));
  const lounge = cells > pods ? cellCentre(pods, across, rows) : null;

  return { width, depth, seats, lounge } satisfies RoomPlan;
};
