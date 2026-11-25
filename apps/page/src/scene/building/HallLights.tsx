import { EXTERIOR_WALL_HEIGHT, HALL_LIGHT_HEIGHT, HALL_LIGHT_SPACING, PALETTE } from "../const";

interface HallLightsProps {
  width: number;
  z: number;
}

/**
 * Linear pendant lights hung on wires down the middle of the hall, along a floor `width` wide, with a
 * lamp under every other one that lights the hall floor without casting shadows.
 */
export const HallLights = ({ width, z }: HallLightsProps) => {
  const count = Math.max(1, Math.floor(width / HALL_LIGHT_SPACING));
  const xs = Array.from({ length: count }, (_, index) => -width / 2 + (width / count) * (index + 0.5));
  const wireLength = EXTERIOR_WALL_HEIGHT - HALL_LIGHT_HEIGHT;

  return (
    <group position={[0, 0, z]}>
      {xs.map((x, index) => (
        <group key={x} position={[x, HALL_LIGHT_HEIGHT, 0]}>
          {[-0.7, 0.7].map(wireX => (
            <mesh key={wireX} position={[wireX, wireLength / 2, 0]}>
              <cylinderGeometry args={[0.01, 0.01, wireLength, 4]} />
              <meshStandardMaterial color={PALETTE.deskLeg} />
            </mesh>
          ))}
          <mesh castShadow>
            <boxGeometry args={[1.9, 0.07, 0.28]} />
            <meshStandardMaterial color={PALETTE.wall} emissive={PALETTE.lightPanel} emissiveIntensity={0.35} />
          </mesh>
          <mesh position={[0, -0.04, 0]}>
            <boxGeometry args={[1.8, 0.02, 0.22]} />
            <meshStandardMaterial color={PALETTE.lightPanel} emissive={PALETTE.lightPanel} emissiveIntensity={2.5} />
          </mesh>
          {index % 2 === 0 && (
            <pointLight position={[0, -0.2, 0]} intensity={5} distance={9} decay={2} color="#fff3d6" />
          )}
        </group>
      ))}
    </group>
  );
};
