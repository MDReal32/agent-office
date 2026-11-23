import { Html } from "@react-three/drei";
import type { RefObject } from "react";

import { ROOM_FLOOR_COLOR, WALL_COLOR, WALL_HEIGHT, WALL_THICKNESS } from "./const";
import { formatRoomName } from "./format-room-name";
import type { RoomLayout } from "./types/room-layout";

interface RoomBlockProps {
  layout: RoomLayout;
  labelLayer: RefObject<HTMLElement>;
}

export const RoomBlock = ({ layout, labelLayer }: RoomBlockProps) => {
  const { room, x, z, width, depth } = layout;
  const wallY = WALL_HEIGHT / 2;

  return (
    <group position={[x, 0, z]}>
      <mesh position={[0, 0.02, 0]} receiveShadow>
        <boxGeometry args={[width, 0.04, depth]} />
        <meshStandardMaterial color={ROOM_FLOOR_COLOR[room.kind]} />
      </mesh>
      <mesh position={[0, wallY, -depth / 2]} castShadow>
        <boxGeometry args={[width, WALL_HEIGHT, WALL_THICKNESS]} />
        <meshStandardMaterial color={WALL_COLOR} />
      </mesh>
      <mesh position={[-width / 2, wallY, 0]} castShadow>
        <boxGeometry args={[WALL_THICKNESS, WALL_HEIGHT, depth]} />
        <meshStandardMaterial color={WALL_COLOR} />
      </mesh>
      <mesh position={[width / 2, wallY, 0]} castShadow>
        <boxGeometry args={[WALL_THICKNESS, WALL_HEIGHT, depth]} />
        <meshStandardMaterial color={WALL_COLOR} />
      </mesh>
      <Html portal={labelLayer} position={[0, 0.1, depth / 2 + 0.45]} center distanceFactor={30} zIndexRange={[10, 0]}>
        <div className="pointer-events-none select-none whitespace-nowrap rounded-md bg-slate-900/80 px-3 py-1 text-lg font-semibold tracking-wide text-slate-200 uppercase">
          {formatRoomName(room.id)}
        </div>
      </Html>
    </group>
  );
};
