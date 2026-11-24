import { Html } from "@react-three/drei";
import type { RefObject } from "react";

import { PartitionWall } from "./building/PartitionWall";
import { DOOR_WIDTH, ROOM_FLOOR_COLOR } from "./const";
import { formatRoomName } from "./format-room-name";
import { Lounge } from "./furniture/Lounge";
import { PottedPlant } from "./furniture/PottedPlant";
import type { RoomLayout } from "./types/room-layout";

interface RoomBlockProps {
  layout: RoomLayout;
  labelLayer: RefObject<HTMLElement>;
}

/**
 * A room: its floor, walls with a door onto the hallway in front, a plant in each front corner, and
 * a lounge in the founders' room when it has the space. Its sign hangs in the hallway by the door.
 */
export const RoomBlock = ({ layout, labelLayer }: RoomBlockProps) => {
  const { room, x, z, width, depth, desks } = layout;
  const frontSegment = (width - DOOR_WIDTH) / 2;
  const frontOffset = (DOOR_WIDTH + frontSegment) / 2;
  const hasLounge = room.kind === "founders" && desks.length <= 2;

  return (
    <group position={[x, 0, z]}>
      <mesh position={[0, 0.02, 0]} receiveShadow>
        <boxGeometry args={[width, 0.04, depth]} />
        <meshStandardMaterial color={ROOM_FLOOR_COLOR[room.kind]} roughness={0.95} />
      </mesh>
      <PartitionWall length={width} position={[0, 0, -depth / 2]} />
      <PartitionWall length={depth} position={[-width / 2, 0, 0]} rotationY={Math.PI / 2} />
      <PartitionWall length={depth} position={[width / 2, 0, 0]} rotationY={Math.PI / 2} />
      <PartitionWall length={frontSegment} position={[-frontOffset, 0, depth / 2]} />
      <PartitionWall length={frontSegment} position={[frontOffset, 0, depth / 2]} />
      <PottedPlant position={[-width / 2 + 0.5, 0, depth / 2 - 0.5]} />
      <PottedPlant position={[width / 2 - 0.5, 0, depth / 2 - 0.5]} />
      {hasLounge && <Lounge position={[width / 2 - 2.3, 0.04, -depth / 2 + 0.95]} />}
      <Html portal={labelLayer} position={[0, 0.1, depth / 2 + 0.6]} center distanceFactor={30} zIndexRange={[10, 0]}>
        <div className="pointer-events-none select-none whitespace-nowrap rounded-md bg-slate-900/80 px-3 py-1 text-lg font-semibold tracking-wide text-slate-200 uppercase">
          {formatRoomName(room.id)}
        </div>
      </Html>
    </group>
  );
};
