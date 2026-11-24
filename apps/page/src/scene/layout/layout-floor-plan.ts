import type { Occupant, Room } from "@example-org/office-api";

import { ENTRANCE_GAP, HALL_WIDTH } from "../const";
import type { PlannedRoom } from "../types/planned-room";
import { measureRow } from "./measure-row";
import { measureRowDepth } from "./measure-row-depth";
import { placeRow } from "./place-row";
import { planRoom } from "./plan-room";
import { splitRows } from "./split-rows";

/**
 * Lays the floor out as two rows of rooms on either side of a hall through the middle, every door
 * opening onto it. The back row is centred; the front row leaves a gap in the middle so the entrance
 * opens straight into the hall. The floor is centred on the origin front to back, the rooms come back
 * in the floor plan's order, and an occupant whose room the plan does not list gets no desk.
 */
export const layoutFloorPlan = (rooms: Room[], occupants: Occupant[]) => {
  const planned = rooms.map(room => {
    const occupantIds = occupants.filter(({ roomId }) => roomId === room.id).map(({ id }) => id);
    return { room, plan: planRoom(room, occupantIds.length), occupantIds } satisfies PlannedRoom;
  });
  const { back, front } = splitRows(planned);
  const backDepth = measureRowDepth(back);
  const hallBack = -(backDepth + HALL_WIDTH + measureRowDepth(front)) / 2 + backDepth;
  const hallFront = hallBack + HALL_WIDTH;
  const frontLeft = front.slice(0, Math.ceil(front.length / 2));
  const frontRight = front.slice(frontLeft.length);
  const placed = [
    ...placeRow(back, -measureRow(back) / 2, hallBack, "back"),
    ...placeRow(frontLeft, -ENTRANCE_GAP / 2 - measureRow(frontLeft), hallFront, "front"),
    ...placeRow(frontRight, ENTRANCE_GAP / 2, hallFront, "front")
  ];

  return rooms.flatMap(room => placed.filter(layout => layout.room === room));
};
