import { ENTRANCE_WIDTH, PALETTE, PLAZA_MARGIN } from "../const";
import { placeTrees } from "./place-trees";
import { Tree } from "./Tree";

interface SurroundingsProps {
  width: number;
  depth: number;
  entranceX: number;
}

/**
 * The ground outside a building `width` by `depth`: grass to the horizon, a paved plaza round the
 * building, a path from the entrance and a ring of trees.
 */
export const Surroundings = ({ width, depth, entranceX }: SurroundingsProps) => {
  const plazaWidth = width + 2 * PLAZA_MARGIN;
  const plazaDepth = depth + 2 * PLAZA_MARGIN;

  return (
    <group>
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, -0.12, 0]} receiveShadow>
        <planeGeometry args={[600, 600]} />
        <meshStandardMaterial color={PALETTE.grass} roughness={1} />
      </mesh>
      <mesh position={[0, -0.1, 0]} receiveShadow>
        <boxGeometry args={[plazaWidth, 0.04, plazaDepth]} />
        <meshStandardMaterial color={PALETTE.plaza} roughness={0.9} />
      </mesh>
      <mesh position={[entranceX, -0.07, depth / 2 + PLAZA_MARGIN]} receiveShadow>
        <boxGeometry args={[ENTRANCE_WIDTH, 0.04, 2 * PLAZA_MARGIN]} />
        <meshStandardMaterial color={PALETTE.exterior} roughness={0.8} />
      </mesh>
      {placeTrees(plazaWidth - 2, plazaDepth - 2).map(position => (
        <Tree key={position.join(":")} position={[...position]} />
      ))}
    </group>
  );
};
