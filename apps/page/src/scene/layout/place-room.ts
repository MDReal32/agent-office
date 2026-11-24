import type { PlannedRoom } from "../types/planned-room";
import type { RoomLayout } from "../types/room-layout";
import type { SpaceFootprint } from "../types/space-footprint";
import { rotateOnFloor } from "./rotate-on-floor";

/**
 * Sets a planned room down on its footprint and seats its occupants at its desks in order. The desks
 * stay centred when the footprint is larger than the plan.
 */
export const placeRoom = ({ room, plan, occupantIds }: PlannedRoom, footprint: SpaceFootprint) => {
  const { x, z, rotation } = footprint;
  const layout: RoomLayout = {
    ...footprint,
    room,
    lounge: plan.lounge,
    desks: occupantIds.flatMap((occupantId, index) => {
      const seat = plan.seats[index];
      if (!seat) {
        return [];
      }

      const turned = rotateOnFloor(seat, rotation);
      return [{ occupantId, x: x + turned.x, z: z + turned.z, rotation: seat.rotation + rotation }];
    })
  };

  return layout;
};
