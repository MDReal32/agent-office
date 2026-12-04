import { RECEPTION_PALETTE } from "./const";

const ARM_SIDES = [-1, 1] as const;

/**
 * A padded armchair whose back is towards +z, so whoever sits in it faces -z.
 */
export const Armchair = () => (
  <group>
    <mesh position={[0, 0.22, 0]} castShadow>
      <boxGeometry args={[0.8, 0.44, 0.78]} />
      <meshStandardMaterial color={RECEPTION_PALETTE.armchair} />
    </mesh>
    <mesh position={[0, 0.62, 0.32]} castShadow>
      <boxGeometry args={[0.8, 0.5, 0.16]} />
      <meshStandardMaterial color={RECEPTION_PALETTE.armchair} />
    </mesh>
    {ARM_SIDES.map(side => (
      <mesh key={side} position={[side * 0.36, 0.52, 0.02]} castShadow>
        <boxGeometry args={[0.1, 0.18, 0.74]} />
        <meshStandardMaterial color={RECEPTION_PALETTE.armchair} />
      </mesh>
    ))}
  </group>
);
