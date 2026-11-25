import { CITY_PALETTE } from "./const";

interface ParkedCarProps {
  color: string;
  position: [number, number, number];
  rotation: number;
}

const WHEELS = [
  [-0.82, 1.3],
  [0.82, 1.3],
  [-0.82, -1.3],
  [0.82, -1.3]
] as const;

/**
 * A saloon car about 4.3 long, its nose towards -z before `rotation` turns it.
 */
export const ParkedCar = ({ color, position, rotation }: ParkedCarProps) => (
  <group position={position} rotation={[0, rotation, 0]}>
    <mesh position={[0, 0.55, 0]} castShadow>
      <boxGeometry args={[1.8, 0.6, 4.3]} />
      <meshStandardMaterial color={color} metalness={0.4} roughness={0.35} />
    </mesh>
    <mesh position={[0, 1.08, 0.2]} castShadow>
      <boxGeometry args={[1.6, 0.5, 2.2]} />
      <meshStandardMaterial color={CITY_PALETTE.carGlass} metalness={0.3} roughness={0.15} />
    </mesh>
    {WHEELS.map(([x, z]) => (
      <mesh key={`${x}:${z}`} position={[x, 0.33, z]} rotation={[0, 0, Math.PI / 2]}>
        <cylinderGeometry args={[0.33, 0.33, 0.24, 14]} />
        <meshStandardMaterial color={CITY_PALETTE.tyre} />
      </mesh>
    ))}
  </group>
);
