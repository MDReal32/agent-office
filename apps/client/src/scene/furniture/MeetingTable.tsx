import { PALETTE } from "../const";
import { OfficeChair } from "./OfficeChair";

interface MeetingTableProps {
  width: number;
  depth: number;
}

/**
 * A long table with chairs down both sides, as many as its length seats, and a screen on a stand
 * against the back wall, for a meeting room `width` by `depth` with its door at +z.
 */
export const MeetingTable = ({ width, depth }: MeetingTableProps) => {
  const length = Math.min(width - 2.4, 5.4);
  const perSide = Math.max(2, Math.floor(length / 1.1));
  const chairXs = Array.from({ length: perSide }, (_, index) => (index - (perSide - 1) / 2) * (length / perSide));
  const tableZ = -0.2;

  return (
    <group>
      <mesh position={[0, 0.74, tableZ]} castShadow receiveShadow>
        <boxGeometry args={[length, 0.07, 1.5]} />
        <meshStandardMaterial color={PALETTE.deskTop} />
      </mesh>
      <mesh position={[0, 0.36, tableZ]} castShadow>
        <boxGeometry args={[length - 0.8, 0.72, 0.5]} />
        <meshStandardMaterial color={PALETTE.deskLeg} />
      </mesh>
      {chairXs.map(x => (
        <group key={x}>
          <group position={[x, 0, tableZ - 1.05]} rotation={[0, Math.PI, 0]}>
            <OfficeChair />
          </group>
          <group position={[x, 0, tableZ + 1.05]}>
            <OfficeChair />
          </group>
        </group>
      ))}
      <group position={[0, 0, -depth / 2 + 0.35]}>
        <mesh position={[0, 0.5, 0]} castShadow>
          <boxGeometry args={[0.1, 1, 0.1]} />
          <meshStandardMaterial color={PALETTE.deskLeg} />
        </mesh>
        <mesh position={[0, 1.35, 0]} castShadow>
          <boxGeometry args={[2.2, 1.2, 0.08]} />
          <meshStandardMaterial color={PALETTE.screen} emissive={PALETTE.glass} emissiveIntensity={0.15} />
        </mesh>
      </group>
    </group>
  );
};
