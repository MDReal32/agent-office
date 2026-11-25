import { ENTRANCE_WIDTH, EXTERIOR_WALL_HEIGHT, FRONT_WALL_HEIGHT, PALETTE } from "../const";
import { PottedPlant } from "../furniture/PottedPlant";
import { GlassPartition } from "./GlassPartition";

interface FrontWallProps {
  length: number;
  z: number;
  entranceX: number;
}

/**
 * The street side of the building: a glass curtain wall on a low sill, which the camera sees through,
 * with the entrance at `entranceX` under a canopy, and a plant either side of it indoors.
 */
export const FrontWall = ({ length, z, entranceX }: FrontWallProps) => {
  const leftLength = length / 2 + entranceX - ENTRANCE_WIDTH / 2;
  const rightLength = length / 2 - entranceX - ENTRANCE_WIDTH / 2;
  const segments = [
    { x: -length / 2 + leftLength / 2, segment: leftLength },
    { x: length / 2 - rightLength / 2, segment: rightLength }
  ];

  return (
    <group position={[0, 0, z]}>
      {segments.map(({ x, segment }) => (
        <GlassPartition
          key={x}
          length={segment}
          height={EXTERIOR_WALL_HEIGHT}
          glazedFrom={FRONT_WALL_HEIGHT}
          baseColor={PALETTE.exterior}
          position={[x, 0, 0]}
        />
      ))}
      <mesh position={[entranceX, EXTERIOR_WALL_HEIGHT + 0.1, 1]} castShadow>
        <boxGeometry args={[ENTRANCE_WIDTH + 1.2, 0.16, 2.2]} />
        <meshStandardMaterial color={PALETTE.canopy} />
      </mesh>
      <PottedPlant position={[entranceX - ENTRANCE_WIDTH / 2 - 0.5, 0, -0.6]} />
      <PottedPlant position={[entranceX + ENTRANCE_WIDTH / 2 + 0.5, 0, -0.6]} />
      <mesh position={[entranceX, 0.03, 0.9]} receiveShadow>
        <boxGeometry args={[ENTRANCE_WIDTH, 0.06, 1.8]} />
        <meshStandardMaterial color={PALETTE.windowFrame} />
      </mesh>
    </group>
  );
};
