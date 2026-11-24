import { PALETTE } from "../const";
import { DESK_LEGS } from "./const";

interface OfficeDeskProps {
  screenColor: string;
  working: boolean;
}

/**
 * A wooden desk with a monitor facing its chair. The screen glows in the occupant's status colour,
 * brighter while they work.
 */
export const OfficeDesk = ({ screenColor, working }: OfficeDeskProps) => (
  <group>
    <mesh position={[0, 0.74, 0]} castShadow receiveShadow>
      <boxGeometry args={[1.9, 0.06, 0.9]} />
      <meshStandardMaterial color={PALETTE.deskTop} roughness={0.6} />
    </mesh>
    {DESK_LEGS.map(([x, z]) => (
      <mesh key={`${x}:${z}`} position={[x, 0.36, z]} castShadow>
        <boxGeometry args={[0.06, 0.72, 0.06]} />
        <meshStandardMaterial color={PALETTE.deskLeg} />
      </mesh>
    ))}
    <mesh position={[0, 0.82, -0.22]} castShadow>
      <boxGeometry args={[0.1, 0.1, 0.1]} />
      <meshStandardMaterial color={PALETTE.monitor} />
    </mesh>
    <mesh position={[0, 1.12, -0.24]} castShadow>
      <boxGeometry args={[0.95, 0.55, 0.05]} />
      <meshStandardMaterial color={PALETTE.monitor} />
    </mesh>
    <mesh position={[0, 1.12, -0.21]}>
      <planeGeometry args={[0.87, 0.47]} />
      <meshStandardMaterial color={screenColor} emissive={screenColor} emissiveIntensity={working ? 1.4 : 0.45} />
    </mesh>
    <mesh position={[0, 0.785, 0.15]}>
      <boxGeometry args={[0.6, 0.02, 0.18]} />
      <meshStandardMaterial color={PALETTE.monitor} />
    </mesh>
  </group>
);
