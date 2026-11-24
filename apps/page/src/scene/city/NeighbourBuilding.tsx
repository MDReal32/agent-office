import { CITY_PALETTE, STOREY_HEIGHT } from "./const";
import type { TowerLot } from "./types/tower-lot";

interface NeighbourBuildingProps {
  lot: TowerLot;
}

/**
 * A building on a neighbouring block: stone with a ribbon window round every storey, or a glass tower
 * with a stone band at every floor, a roof slab and a plant room on the roof.
 */
export const NeighbourBuilding = ({ lot }: NeighbourBuildingProps) => {
  const { x, z, width, depth, height, color, glassy } = lot;
  const storeys = Math.round(height / STOREY_HEIGHT);
  const bandYs = Array.from({ length: storeys }, (_, index) => (index + 0.55) * STOREY_HEIGHT);

  return (
    <group position={[x, 0, z]}>
      <mesh position={[0, height / 2, 0]} receiveShadow>
        <boxGeometry args={[width, height, depth]} />
        <meshStandardMaterial
          color={glassy ? CITY_PALETTE.glassTower : color}
          roughness={glassy ? 0.25 : 0.9}
          metalness={glassy ? 0.35 : 0}
        />
      </mesh>
      {bandYs.map(y => (
        <mesh key={y} position={[0, y, 0]}>
          <boxGeometry args={[width + 0.08, glassy ? 0.4 : 1.4, depth + 0.08]} />
          <meshStandardMaterial
            color={glassy ? color : CITY_PALETTE.window}
            roughness={glassy ? 0.9 : 0.2}
            metalness={glassy ? 0 : 0.3}
          />
        </mesh>
      ))}
      <mesh position={[0, height + 0.15, 0]}>
        <boxGeometry args={[width + 0.3, 0.3, depth + 0.3]} />
        <meshStandardMaterial color={CITY_PALETTE.roof} />
      </mesh>
      <mesh position={[width * 0.15, height + 0.9, -depth * 0.1]}>
        <boxGeometry args={[Math.min(4, width / 3), 1.2, Math.min(3, depth / 3)]} />
        <meshStandardMaterial color={CITY_PALETTE.rooftopUnit} />
      </mesh>
    </group>
  );
};
