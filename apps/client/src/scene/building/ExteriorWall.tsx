import { EXTERIOR_WALL_HEIGHT, PALETTE, WALL_THICKNESS, WINDOW_WIDTH } from "../const";
import { WindowPane } from "./WindowPane";

interface ExteriorWallProps {
  length: number;
  position: [number, number, number];
  rotationY?: number;
}

/**
 * A full-height outer wall along its own x axis, with windows spaced evenly along it.
 */
export const ExteriorWall = ({ length, position, rotationY = 0 }: ExteriorWallProps) => {
  const windowCount = Math.max(0, Math.floor(length / (WINDOW_WIDTH * 1.8)));
  const spacing = length / windowCount;
  const windows = Array.from({ length: windowCount }, (_, index) => -length / 2 + spacing * (index + 0.5));

  return (
    <group position={position} rotation={[0, rotationY, 0]}>
      <mesh position={[0, EXTERIOR_WALL_HEIGHT / 2, 0]} castShadow receiveShadow>
        <boxGeometry args={[length, EXTERIOR_WALL_HEIGHT, WALL_THICKNESS]} />
        <meshStandardMaterial color={PALETTE.exterior} />
      </mesh>
      <mesh position={[0, EXTERIOR_WALL_HEIGHT + 0.06, 0]}>
        <boxGeometry args={[length + 0.1, 0.12, WALL_THICKNESS + 0.12]} />
        <meshStandardMaterial color={PALETTE.windowFrame} />
      </mesh>
      {windows.map(x => (
        <WindowPane key={x} x={x} />
      ))}
    </group>
  );
};
