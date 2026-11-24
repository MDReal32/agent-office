import { PALETTE, WALL_THICKNESS, WINDOW_BOTTOM, WINDOW_TOP, WINDOW_WIDTH } from "../const";

interface WindowPaneProps {
  x: number;
}

/**
 * One window through an exterior wall, centred `x` along it: a dark frame, a mullion and glass that
 * stands proud of both faces so it shows from inside and out.
 */
export const WindowPane = ({ x }: WindowPaneProps) => {
  const height = WINDOW_TOP - WINDOW_BOTTOM;
  const y = WINDOW_BOTTOM + height / 2;

  return (
    <group position={[x, y, 0]}>
      <mesh>
        <boxGeometry args={[WINDOW_WIDTH + 0.14, height + 0.14, WALL_THICKNESS + 0.02]} />
        <meshStandardMaterial color={PALETTE.windowFrame} />
      </mesh>
      <mesh>
        <boxGeometry args={[WINDOW_WIDTH, height, WALL_THICKNESS + 0.04]} />
        <meshStandardMaterial
          color={PALETTE.glass}
          metalness={0.3}
          roughness={0.1}
          emissive={PALETTE.glass}
          emissiveIntensity={0.25}
        />
      </mesh>
      <mesh>
        <boxGeometry args={[0.06, height, WALL_THICKNESS + 0.06]} />
        <meshStandardMaterial color={PALETTE.windowFrame} />
      </mesh>
    </group>
  );
};
