import { CITY_PALETTE } from "./const";

interface StreetLampProps {
  position: [number, number, number];
  rotation: number;
}

/**
 * A street lamp: a pole with an arm reaching over the street, which lies towards +z before `rotation`
 * turns it.
 */
export const StreetLamp = ({ position, rotation }: StreetLampProps) => (
  <group position={position} rotation={[0, rotation, 0]}>
    <mesh position={[0, 2.5, 0]} castShadow>
      <cylinderGeometry args={[0.06, 0.09, 5, 8]} />
      <meshStandardMaterial color={CITY_PALETTE.lampPost} metalness={0.4} />
    </mesh>
    <mesh position={[0, 4.95, 0.6]}>
      <boxGeometry args={[0.08, 0.08, 1.2]} />
      <meshStandardMaterial color={CITY_PALETTE.lampPost} metalness={0.4} />
    </mesh>
    <mesh position={[0, 4.88, 1.15]}>
      <boxGeometry args={[0.3, 0.1, 0.55]} />
      <meshStandardMaterial color={CITY_PALETTE.lampLight} emissive={CITY_PALETTE.lampLight} emissiveIntensity={0.4} />
    </mesh>
  </group>
);
