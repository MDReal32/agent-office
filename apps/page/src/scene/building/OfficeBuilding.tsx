import { PALETTE } from "../const";
import { ExteriorWall } from "./ExteriorWall";
import { FrontWall } from "./FrontWall";

interface OfficeBuildingProps {
  width: number;
  depth: number;
  entranceX: number;
}

/**
 * The building around the rooms, `width` by `depth` and centred on the origin: a hallway floor, outer
 * walls with windows at the back and sides, and the cut-down front with its entrance.
 */
export const OfficeBuilding = ({ width, depth, entranceX }: OfficeBuildingProps) => (
  <group>
    <mesh position={[0, -0.03, 0]} receiveShadow>
      <boxGeometry args={[width, 0.1, depth]} />
      <meshStandardMaterial color={PALETTE.hallway} roughness={0.55} />
    </mesh>
    <ExteriorWall length={width} position={[0, 0, -depth / 2]} />
    <ExteriorWall length={depth} position={[-width / 2, 0, 0]} rotationY={Math.PI / 2} />
    <ExteriorWall length={depth} position={[width / 2, 0, 0]} rotationY={Math.PI / 2} />
    <FrontWall length={width} z={depth / 2} entranceX={entranceX} />
  </group>
);
