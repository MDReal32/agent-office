import type { ReactNode } from "react";

import type { SpaceFootprint } from "../types/space-footprint";
import { HallWall } from "./HallWall";
import { PartitionWall } from "./PartitionWall";

interface SpaceShellProps {
  footprint: SpaceFootprint;
  floorColor: string;
  walled: boolean;
  children: ReactNode;
}

/**
 * The floor and walls of one room or shared space, turned so its +z side faces the hall, with what
 * stands in it drawn in the same frame. Neighbours share the wall between them. An open front leaves
 * the hall side without a wall, and an unwalled space, the reception, has no walls at all.
 */
export const SpaceShell = ({ footprint, floorColor, walled, children }: SpaceShellProps) => {
  const { x, z, width, depth, rotation, opening } = footprint;

  return (
    <group position={[x, 0, z]} rotation={[0, rotation, 0]}>
      <mesh position={[0, 0.02, 0]} receiveShadow>
        <boxGeometry args={[width, 0.04, depth]} />
        <meshStandardMaterial color={floorColor} roughness={0.95} />
      </mesh>
      {walled && (
        <group>
          <PartitionWall length={width} position={[0, 0, -depth / 2]} />
          <PartitionWall length={depth} position={[-width / 2, 0, 0]} rotationY={Math.PI / 2} />
          <PartitionWall length={depth} position={[width / 2, 0, 0]} rotationY={Math.PI / 2} />
          {opening.kind === "door" && <HallWall width={width} z={depth / 2} door={opening} />}
        </group>
      )}
      {children}
    </group>
  );
};
