import { ENTRANCE_WIDTH } from "../const";
import { CITY_PALETTE, CURBSIDE_INSET, CURBSIDE_SPACING, PLAZA_MARGIN } from "./const";
import { placeCurbside } from "./layout/place-curbside";
import { StreetLamp } from "./StreetLamp";
import { StreetTree } from "./StreetTree";

interface SitePlazaProps {
  width: number;
  depth: number;
  blockWidth: number;
  blockDepth: number;
  entranceX: number;
}

/**
 * The office's own block round a building `width` by `depth`: paving, a path from the entrance to the
 * sidewalk, a hedge planter either side of it, and street lamps and trees taking turns along the curb.
 */
export const SitePlaza = ({ width, depth, blockWidth, blockDepth, entranceX }: SitePlazaProps) => {
  const pathLength = (blockDepth - depth) / 2;
  const curbside = placeCurbside(blockWidth, blockDepth, CURBSIDE_INSET, CURBSIDE_SPACING, entranceX, ENTRANCE_WIDTH);

  return (
    <group>
      <mesh position={[0, 0.005, 0]} receiveShadow>
        <boxGeometry args={[width + 2 * PLAZA_MARGIN, 0.01, depth + 2 * PLAZA_MARGIN]} />
        <meshStandardMaterial color={CITY_PALETTE.paving} roughness={0.9} />
      </mesh>
      <mesh position={[entranceX, 0.012, depth / 2 + pathLength / 2]} receiveShadow>
        <boxGeometry args={[ENTRANCE_WIDTH, 0.01, pathLength]} />
        <meshStandardMaterial color={CITY_PALETTE.path} roughness={0.85} />
      </mesh>
      {[-1, 1].map(side => (
        <group key={side} position={[entranceX + side * (ENTRANCE_WIDTH / 2 + 3.5), 0, depth / 2 + PLAZA_MARGIN / 2]}>
          <mesh position={[0, 0.25, 0]} castShadow receiveShadow>
            <boxGeometry args={[5, 0.5, 1.4]} />
            <meshStandardMaterial color={CITY_PALETTE.planter} />
          </mesh>
          <mesh position={[0, 0.75, 0]} castShadow>
            <boxGeometry args={[4.7, 0.5, 1.1]} />
            <meshStandardMaterial color={CITY_PALETTE.hedge} roughness={1} />
          </mesh>
        </group>
      ))}
      {curbside.map(({ x, z, rotation, index }) =>
        index % 2 === 0 ? (
          <StreetLamp key={`${x}:${z}`} position={[x, 0, z]} rotation={rotation} />
        ) : (
          <StreetTree key={`${x}:${z}`} position={[x, 0, z]} />
        )
      )}
    </group>
  );
};
