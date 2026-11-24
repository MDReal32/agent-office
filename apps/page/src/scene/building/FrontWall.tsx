import { ENTRANCE_WIDTH, FRONT_WALL_HEIGHT, PALETTE, WALL_THICKNESS } from "../const";
import { PottedPlant } from "../furniture/PottedPlant";

interface FrontWallProps {
  length: number;
  z: number;
}

/**
 * The street side of the building, cut down to a sill so the camera sees in, with the entrance in the
 * middle and a plant either side of it indoors.
 */
export const FrontWall = ({ length, z }: FrontWallProps) => {
  const segment = (length - ENTRANCE_WIDTH) / 2;
  const offsets = [-(ENTRANCE_WIDTH + segment) / 2, (ENTRANCE_WIDTH + segment) / 2];

  return (
    <group position={[0, 0, z]}>
      {offsets.map(x => (
        <group key={x} position={[x, 0, 0]}>
          <mesh position={[0, FRONT_WALL_HEIGHT / 2, 0]} castShadow receiveShadow>
            <boxGeometry args={[segment, FRONT_WALL_HEIGHT, WALL_THICKNESS * 2]} />
            <meshStandardMaterial color={PALETTE.exterior} />
          </mesh>
          <mesh position={[0, FRONT_WALL_HEIGHT + 0.03, 0]}>
            <boxGeometry args={[segment, 0.06, WALL_THICKNESS * 2 + 0.08]} />
            <meshStandardMaterial color={PALETTE.windowFrame} />
          </mesh>
        </group>
      ))}
      <PottedPlant position={[-ENTRANCE_WIDTH / 2 - 0.5, 0, -0.6]} />
      <PottedPlant position={[ENTRANCE_WIDTH / 2 + 0.5, 0, -0.6]} />
      <mesh position={[0, 0.03, 0.9]} receiveShadow>
        <boxGeometry args={[ENTRANCE_WIDTH, 0.06, 1.8]} />
        <meshStandardMaterial color={PALETTE.windowFrame} />
      </mesh>
    </group>
  );
};
