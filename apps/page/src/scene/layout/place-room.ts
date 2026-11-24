import type { Room } from "@example-org/office-api";

import type { FloorSpot } from "../types/floor-spot";
import type { RoomLayout } from "../types/room-layout";
import type { RoomPlan } from "../types/room-plan";
import { rotateOnFloor } from "./rotate-on-floor";

/**
 * Sets a planned room down with its centre at `centre`, turned by `rotation`, and seats its occupants
 * at its desks in order.
 */
export const placeRoom = (room: Room, plan: RoomPlan, occupantIds: string[], centre: FloorSpot, rotation: number) => {
  const layout: RoomLayout = {
    room,
    x: centre.x,
    z: centre.z,
    width: plan.width,
    depth: plan.depth,
    rotation,
    lounge: plan.lounge,
    desks: occupantIds.flatMap((occupantId, index) => {
      const seat = plan.seats[index];
      if (!seat) {
        return [];
      }

      const turned = rotateOnFloor(seat, rotation);
      return [{ occupantId, x: centre.x + turned.x, z: centre.z + turned.z, rotation: seat.rotation + rotation }];
    })
  };

  return layout;
};
