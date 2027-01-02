import type { ReactNode } from "react";

import { PALETTE, PARTITION_BASE_HEIGHT, PARTITION_HEIGHT } from "../const";
import type { SpaceFootprint } from "../types/space-footprint";
import { GlassPartition } from "./GlassPartition";
import { HallWall } from "./HallWall";

interface SpaceShellProps {
  footprint: SpaceFootprint;
  floorColor: string;
  walled: boolean;
  frosted: boolean;
  children: ReactNode;
}

/**
 * The floor and walls of one room or shared space, turned so its +z side faces the hall, with what
 * stands in it drawn in the same frame. Its back is the building's outer wall, so it draws none. Its
 * sides are solid walls with glass above, shared with its neighbours, and its hall side is a glass
 * front with doors, or nothing for an open front. An unwalled space, the reception, has no walls at all.
 */
export const SpaceShell = ({ footprint, floorColor, walled, frosted, children }: SpaceShellProps) => {
  const { x, z, width, depth, rotation, opening } = footprint;

  return (
    <group position={[x, 0, z]} rotation={[0, rotation, 0]}>
      <mesh position={[0, 0.02, 0]} receiveShadow>
        <boxGeometry args={[width, 0.04, depth]} />
        <meshStandardMaterial color={floorColor} roughness={0.95} />
      </mesh>
      {walled && (
        <group>
          {[-1, 1].map(side => (
            <GlassPartition
              key={side}
              length={depth}
              height={PARTITION_HEIGHT}
              glazedFrom={PARTITION_BASE_HEIGHT}
              baseColor={PALETTE.wall}
              position={[(side * width) / 2, 0, 0]}
              rotationY={Math.PI / 2}
              frosted={frosted}
            />
          ))}
          {opening.kind === "door" && <HallWall width={width} z={depth / 2} door={opening} frosted={frosted} />}
        </group>
      )}
      {children}
    </group>
  );
};
