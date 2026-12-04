import { PALETTE } from "../const";

interface TreeProps {
  position: [number, number, number];
}

export const Tree = ({ position }: TreeProps) => (
  <group position={position}>
    <mesh position={[0, 0.9, 0]} castShadow>
      <cylinderGeometry args={[0.16, 0.22, 1.8, 10]} />
      <meshStandardMaterial color={PALETTE.trunk} />
    </mesh>
    <mesh position={[0, 2.4, 0]} castShadow>
      <sphereGeometry args={[1.1, 16, 12]} />
      <meshStandardMaterial color={PALETTE.leaf} roughness={0.9} />
    </mesh>
    <mesh position={[0.4, 3.2, 0.2]} castShadow>
      <sphereGeometry args={[0.75, 16, 12]} />
      <meshStandardMaterial color={PALETTE.leaf} roughness={0.9} />
    </mesh>
  </group>
);
