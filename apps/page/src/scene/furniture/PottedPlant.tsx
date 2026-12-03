import { PALETTE } from "../const";

interface PottedPlantProps {
  position: [number, number, number];
}

export const PottedPlant = ({ position }: PottedPlantProps) => (
  <group position={position}>
    <mesh position={[0, 0.22, 0]} castShadow>
      <cylinderGeometry args={[0.24, 0.18, 0.44, 12]} />
      <meshStandardMaterial color={PALETTE.pot} />
    </mesh>
    <mesh position={[0, 0.78, 0]} castShadow>
      <sphereGeometry args={[0.42, 14, 10]} />
      <meshStandardMaterial color={PALETTE.leaf} roughness={0.9} />
    </mesh>
    <mesh position={[0.12, 1.12, -0.05]} castShadow>
      <sphereGeometry args={[0.28, 14, 10]} />
      <meshStandardMaterial color={PALETTE.leaf} roughness={0.9} />
    </mesh>
  </group>
);
