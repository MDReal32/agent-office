import type { Occupant, Room } from "@example-org/office-api";

import { HALL_WIDTH } from "../const";
import type { FloorLayout } from "../types/floor-layout";
import type { PlannedRoom } from "../types/planned-room";
import { facilitySlot } from "./facility-slot";
import { fillRow } from "./fill-row";
import { measureFloorWidth } from "./measure-floor-width";
import { measureRowDepth } from "./measure-row-depth";
import { placeRow } from "./place-row";
import { planRoom } from "./plan-room";
import { roomSlot } from "./room-slot";
import { splitRows } from "./split-rows";

/**
 * Lays the floor out the way an office floor is built: a hall through the middle, and on both sides
 * rooms that share their walls and run from the hall to the outer walls. The back row ends with the
 * meeting room. The front row runs from the kitchen to the restrooms, with the reception among its
 * rooms and the entrance opening into the middle of it. Rooms differ in size with the people in them,
 * and both rows widen to the wider one, so nothing is left over at the outer walls.
 *
 * The floor is centred on the origin, the rooms come back in the floor plan's order, and an occupant
 * whose room the plan does not list gets no desk.
 */
export const layoutFloorPlan = (rooms: Room[], occupants: Occupant[]) => {
  const planned = rooms.map(room => {
    const occupantIds = occupants.filter(({ roomId }) => roomId === room.id).map(({ id }) => id);
    return { room, plan: planRoom(room, occupantIds.length), occupantIds } satisfies PlannedRoom;
  });
  const rows = splitRows(planned);
  const width = measureFloorWidth(rows);
  const backDepth = measureRowDepth(rows.back);
  const frontDepth = measureRowDepth([...rows.frontLeft, ...rows.frontRight]);
  const depth = backDepth + HALL_WIDTH + frontDepth;
  const hallBack = -depth / 2 + backDepth;
  const backSlots = [...rows.back.map(roomSlot), facilitySlot("meeting")];
  const frontSlots = [
    facilitySlot("kitchen"),
    ...rows.frontLeft.map(roomSlot),
    facilitySlot("reception"),
    ...rows.frontRight.map(roomSlot),
    facilitySlot("restrooms")
  ];
  const placedRows = [
    placeRow(fillRow(backSlots, width), -width / 2, hallBack, backDepth, 0),
    placeRow(fillRow(frontSlots, width), -width / 2, hallBack + HALL_WIDTH, frontDepth, Math.PI)
  ];
  const placedRooms = placedRows.flatMap(row => row.rooms);
  const facilities = placedRows.flatMap(row => row.facilities);

  return {
    rooms: rooms.flatMap(room => placedRooms.filter(layout => layout.room === room)),
    facilities,
    width,
    depth,
    hallZ: hallBack + HALL_WIDTH / 2,
    entranceX: facilities.find(({ kind }) => kind === "reception")?.x ?? 0
  } satisfies FloorLayout;
};
