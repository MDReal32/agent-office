import { PALETTE } from "../const";

interface KitchenCornerProps {
  width: number;
  depth: number;
}

/**
 * A counter along the back wall with a fridge at its end, and small round tables with two stools each,
 * as many as the floor holds, for a kitchen `width` by `depth` open to the hall at +z.
 */
export const KitchenCorner = ({ width, depth }: KitchenCornerProps) => {
  const counterLength = width - 1.4;
  const backZ = -depth / 2;
  const tables = Math.max(1, Math.floor((width - 1) / 2.6));
  const tableXs = Array.from({ length: tables }, (_, index) => (index - (tables - 1) / 2) * ((width - 1) / tables));

  return (
    <group>
      <mesh position={[-0.4, 0.45, backZ + 0.45]} castShadow receiveShadow>
        <boxGeometry args={[counterLength, 0.9, 0.7]} />
        <meshStandardMaterial color={PALETTE.counter} />
      </mesh>
      <mesh position={[-0.4, 0.92, backZ + 0.45]}>
        <boxGeometry args={[counterLength, 0.04, 0.74]} />
        <meshStandardMaterial color={PALETTE.windowFrame} />
      </mesh>
      <mesh position={[width / 2 - 0.6, 0.95, backZ + 0.5]} castShadow>
        <boxGeometry args={[0.8, 1.9, 0.75]} />
        <meshStandardMaterial color={PALETTE.fridge} metalness={0.3} roughness={0.4} />
      </mesh>
      {tableXs.map(x => (
        <group key={x} position={[x, 0, 0.8]}>
          <mesh position={[0, 0.74, 0]} castShadow receiveShadow>
            <cylinderGeometry args={[0.5, 0.5, 0.05, 20]} />
            <meshStandardMaterial color={PALETTE.deskTop} />
          </mesh>
          <mesh position={[0, 0.36, 0]}>
            <cylinderGeometry args={[0.05, 0.05, 0.72, 8]} />
            <meshStandardMaterial color={PALETTE.deskLeg} />
          </mesh>
          {[-0.8, 0.8].map(stoolX => (
            <mesh key={stoolX} position={[stoolX, 0.25, 0]} castShadow>
              <cylinderGeometry args={[0.22, 0.2, 0.5, 14]} />
              <meshStandardMaterial color={PALETTE.sofa} />
            </mesh>
          ))}
        </group>
      ))}
    </group>
  );
};
