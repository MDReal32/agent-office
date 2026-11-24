import { SpaceShell } from "./building/SpaceShell";
import { ROOM_FLOOR_COLOR } from "./const";
import { formatRoomName } from "./format-room-name";
import { Lounge } from "./furniture/Lounge";
import { PottedPlant } from "./furniture/PottedPlant";
import { SpaceSign } from "./SpaceSign";
import type { RoomLayout } from "./types/room-layout";

interface RoomBlockProps {
  layout: RoomLayout;
}

/**
 * A team room: its shell, a plant in each corner away from the door, the lounge its plan keeps room
 * for, and its sign hanging over the middle of its hall wall, so neighbouring signs never meet. Its desks are drawn on their own.
 */
export const RoomBlock = ({ layout }: RoomBlockProps) => {
  const { room, width, depth, lounge } = layout;

  return (
    <SpaceShell footprint={layout} floorColor={ROOM_FLOOR_COLOR[room.kind]} walled frosted={false}>
      <PottedPlant position={[-width / 2 + 0.5, 0, -depth / 2 + 0.5]} />
      <PottedPlant position={[width / 2 - 0.5, 0, -depth / 2 + 0.5]} />
      {lounge && <Lounge position={[lounge.x, 0.04, lounge.z - 0.4]} />}
      <SpaceSign name={formatRoomName(room.id)} x={0} z={depth / 2} />
    </SpaceShell>
  );
};
