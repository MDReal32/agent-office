import { CITY_PALETTE, PLAZA_MARGIN, SIDEWALK_WIDTH } from "./const";
import { planCityBlocks } from "./layout/plan-city-blocks";
import { planParking } from "./layout/plan-parking";
import { planTowers } from "./layout/plan-towers";
import { NeighbourBuilding } from "./NeighbourBuilding";
import { ParkingLot } from "./ParkingLot";
import { SitePlaza } from "./SitePlaza";
import { StreetMarkings } from "./StreetMarkings";

interface SurroundingsProps {
  width: number;
  depth: number;
  entranceX: number;
}

/**
 * The city round a building `width` by `depth`: the office's own block with its plaza, and a grid of
 * blocks round it parted by streets, with a parking lot across the street in front and neighbouring
 * buildings on the rest. Every block is a raised slab of sidewalk on the asphalt, so the streets are
 * what lies between them.
 */
export const Surroundings = ({ width, depth, entranceX }: SurroundingsProps) => {
  const blockWidth = width + 2 * (PLAZA_MARGIN + SIDEWALK_WIDTH);
  const blockDepth = depth + 2 * (PLAZA_MARGIN + SIDEWALK_WIDTH);
  const blocks = planCityBlocks(blockWidth, blockDepth);

  return (
    <group>
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, -0.12, 0]} receiveShadow>
        <planeGeometry args={[1200, 1200]} />
        <meshStandardMaterial color={CITY_PALETTE.asphalt} roughness={0.95} />
      </mesh>
      <StreetMarkings blockWidth={blockWidth} blockDepth={blockDepth} entranceX={entranceX} />
      {blocks.map(block => (
        <group key={`${block.column}:${block.row}`}>
          <mesh position={[block.x, -0.06, block.z]} receiveShadow>
            <boxGeometry args={[blockWidth, 0.12, blockDepth]} />
            <meshStandardMaterial color={CITY_PALETTE.sidewalk} roughness={0.9} />
          </mesh>
          {block.role === "site" && (
            <SitePlaza
              width={width}
              depth={depth}
              blockWidth={blockWidth}
              blockDepth={blockDepth}
              entranceX={entranceX}
            />
          )}
          {block.role === "parking" && (
            <ParkingLot x={block.x} z={block.z} width={blockWidth} bays={planParking(block, blockWidth)} />
          )}
          {block.role !== "site" &&
            block.role !== "parking" &&
            planTowers(block, block.role, blockWidth, blockDepth).map(lot => (
              <NeighbourBuilding key={`${lot.x}:${lot.z}`} lot={lot} />
            ))}
        </group>
      ))}
    </group>
  );
};
