import { CITY_PALETTE } from "./const";
import { Tree } from "./Tree";

interface StreetTreeProps {
  position: [number, number, number];
}

/**
 * A tree planted in a square pit in the sidewalk.
 */
export const StreetTree = ({ position }: StreetTreeProps) => (
  <group position={position}>
    <mesh position={[0, 0.01, 0]} receiveShadow>
      <boxGeometry args={[1.3, 0.02, 1.3]} />
      <meshStandardMaterial color={CITY_PALETTE.pit} />
    </mesh>
    <Tree position={[0, 0, 0]} />
  </group>
);
