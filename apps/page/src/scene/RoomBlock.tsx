import type { RefObject } from "react";

import { SpaceShell } from "./building/SpaceShell";
import { ROOM_FLOOR_COLOR } from "./const";
import { formatRoomName } from "./format-room-name";
import { Lounge } from "./furniture/Lounge";
import { PottedPlant } from "./furniture/PottedPlant";
import { SpaceSign } from "./SpaceSign";
import type { RoomLayout } from "./types/room-layout";

interface RoomBlockProps {
  layout: RoomLayout;
  labelLayer: RefObject<HTMLElement>;
}

/**
 * A team room: its shell, a plant in each corner away from the door, the lounge its plan keeps room
 * for, and its sign in the hall, centred on its wall so neighbouring signs never meet. Its desks are drawn on their own.
 */
export const RoomBlock = ({ layout, labelLayer }: RoomBlockProps) => {
  const { room, width, depth, lounge } = layout;

  return (
    <SpaceShell footprint={layout} floorColor={ROOM_FLOOR_COLOR[room.kind]} walled frosted={false}>
      <PottedPlant position={[-width / 2 + 0.5, 0, -depth / 2 + 0.5]} />
      <PottedPlant position={[width / 2 - 0.5, 0, -depth / 2 + 0.5]} />
      {lounge && <Lounge position={[lounge.x, 0.04, lounge.z - 0.4]} />}
      <SpaceSign name={formatRoomName(room.id)} position={[0, 0.1, depth / 2 + 0.6]} labelLayer={labelLayer} />
    </SpaceShell>
  );
};
