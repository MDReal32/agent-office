import { PALETTE, WALL_HEIGHT, WALL_THICKNESS } from "../const";

interface PartitionWallProps {
  length: number;
  position: [number, number, number];
  rotationY?: number;
}

/**
 * A room's inner wall along its own x axis, cut down like the rest of the floor so the camera sees
 * over it, with a trim along the top.
 */
export const PartitionWall = ({ length, position, rotationY = 0 }: PartitionWallProps) => (
  <group position={position} rotation={[0, rotationY, 0]}>
    <mesh position={[0, WALL_HEIGHT / 2, 0]} castShadow receiveShadow>
      <boxGeometry args={[length, WALL_HEIGHT, WALL_THICKNESS]} />
      <meshStandardMaterial color={PALETTE.wall} />
    </mesh>
    <mesh position={[0, WALL_HEIGHT + 0.02, 0]}>
      <boxGeometry args={[length, 0.04, WALL_THICKNESS + 0.04]} />
      <meshStandardMaterial color={PALETTE.wallTrim} />
    </mesh>
  </group>
);
