import { PALETTE } from "../const";

interface LoungeProps {
  position: [number, number, number];
}

/**
 * A sofa against the wall behind it, a rug and a coffee table, for the founders' room.
 */
export const Lounge = ({ position }: LoungeProps) => (
  <group position={position}>
    <mesh position={[0, 0.015, 0.6]} receiveShadow>
      <boxGeometry args={[3.2, 0.03, 2.2]} />
      <meshStandardMaterial color={PALETTE.rug} roughness={1} />
    </mesh>
    <mesh position={[0, 0.25, -0.35]} castShadow>
      <boxGeometry args={[2.6, 0.5, 0.9]} />
      <meshStandardMaterial color={PALETTE.sofa} />
    </mesh>
    <mesh position={[0, 0.7, -0.72]} castShadow>
      <boxGeometry args={[2.6, 0.5, 0.2]} />
      <meshStandardMaterial color={PALETTE.sofa} />
    </mesh>
    {[-1.4, 1.4].map(x => (
      <mesh key={x} position={[x, 0.45, -0.35]} castShadow>
        <boxGeometry args={[0.2, 0.4, 0.9]} />
        <meshStandardMaterial color={PALETTE.sofa} />
      </mesh>
    ))}
    <mesh position={[0, 0.22, 0.8]} castShadow>
      <boxGeometry args={[1.3, 0.06, 0.7]} />
      <meshStandardMaterial color={PALETTE.deskTop} />
    </mesh>
    <mesh position={[0, 0.1, 0.8]}>
      <boxGeometry args={[1.1, 0.2, 0.5]} />
      <meshStandardMaterial color={PALETTE.deskLeg} />
    </mesh>
  </group>
);
