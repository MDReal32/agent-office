import { PALETTE } from "../const";

/**
 * A swivel chair whose back is towards +z, so whoever sits in it faces -z.
 */
export const OfficeChair = () => (
  <group>
    <mesh position={[0, 0.04, 0]}>
      <cylinderGeometry args={[0.32, 0.32, 0.05, 5]} />
      <meshStandardMaterial color={PALETTE.chair} />
    </mesh>
    <mesh position={[0, 0.24, 0]}>
      <cylinderGeometry args={[0.04, 0.04, 0.38, 8]} />
      <meshStandardMaterial color={PALETTE.deskLeg} />
    </mesh>
    <mesh position={[0, 0.46, 0]} castShadow>
      <boxGeometry args={[0.6, 0.08, 0.56]} />
      <meshStandardMaterial color={PALETTE.chair} />
    </mesh>
    <mesh position={[0, 0.8, 0.3]} castShadow>
      <boxGeometry args={[0.56, 0.6, 0.07]} />
      <meshStandardMaterial color={PALETTE.chair} />
    </mesh>
  </group>
);
