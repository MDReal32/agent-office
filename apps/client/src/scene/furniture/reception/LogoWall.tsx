import { RECEPTION_PALETTE } from "./const";

interface LogoWallProps {
  length: number;
}

const PAGE_SIDES = [-1, 1] as const;

/**
 * A free-standing wood feature wall behind the receptionist, `length` long along x, facing the
 * entrance at -z, with the logo on it: an open book of two tilted pages over a bar for the name.
 */
export const LogoWall = ({ length }: LogoWallProps) => (
  <group>
    <mesh position={[0, 1.2, 0]} castShadow receiveShadow>
      <boxGeometry args={[length, 2.4, 0.14]} />
      <meshStandardMaterial color={RECEPTION_PALETTE.featureWall} roughness={0.8} />
    </mesh>
    <group position={[0, 1.75, -0.08]}>
      {PAGE_SIDES.map(side => (
        <mesh key={side} position={[side * 0.24, 0, 0]} rotation={[0, 0, side * -0.22]}>
          <boxGeometry args={[0.42, 0.46, 0.03]} />
          <meshStandardMaterial color={RECEPTION_PALETTE.logo} />
        </mesh>
      ))}
      <mesh position={[0, -0.48, 0]}>
        <boxGeometry args={[Math.min(1.3, length - 0.4), 0.12, 0.03]} />
        <meshStandardMaterial color={RECEPTION_PALETTE.logoText} />
      </mesh>
    </group>
  </group>
);
