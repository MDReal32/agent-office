import { ENTRANCE_WIDTH } from "../../const";
import { PottedPlant } from "../PottedPlant";
import {
  COUNTER_MAX_LENGTH,
  COUNTER_MIN_LENGTH,
  LOGO_WALL_OFFSET,
  RECEPTION_CENTER_Z,
  RECEPTION_PALETTE,
  WALKWAY_HALF_WIDTH
} from "./const";
import { LogoWall } from "./LogoWall";
import { ReceptionCounter } from "./ReceptionCounter";
import { WaitingArea } from "./WaitingArea";

interface ReceptionAreaProps {
  width: number;
  depth: number;
}

/**
 * The reception, `width` by `depth`, with the entrance at -z and the hall at +z. The walk from the
 * entrance mat to the hall stays clear down the middle. To one side of it the counter faces the
 * entrance, with the receptionist behind it in front of a logo wall, and visitors wait on the other
 * side.
 */
export const ReceptionArea = ({ width, depth }: ReceptionAreaProps) => {
  const halfWidth = width / 2;
  const sideWidth = halfWidth - WALKWAY_HALF_WIDTH;
  const counterLength = Math.min(COUNTER_MAX_LENGTH, Math.max(COUNTER_MIN_LENGTH, sideWidth - 0.4));
  const counterX = WALKWAY_HALF_WIDTH + sideWidth / 2;

  return (
    <group>
      <mesh position={[0, 0.012, -depth / 2 + 0.75]} receiveShadow>
        <boxGeometry args={[ENTRANCE_WIDTH - 0.8, 0.024, 1.2]} />
        <meshStandardMaterial color={RECEPTION_PALETTE.mat} roughness={1} />
      </mesh>
      <group position={[counterX, 0, RECEPTION_CENTER_Z]}>
        <ReceptionCounter length={counterLength} />
      </group>
      <group position={[counterX, 0, RECEPTION_CENTER_Z + LOGO_WALL_OFFSET]}>
        <LogoWall length={counterLength + 0.8} />
      </group>
      <group position={[-halfWidth, 0, RECEPTION_CENTER_Z]}>
        <WaitingArea />
      </group>
      <PottedPlant position={[halfWidth - 0.45, 0, RECEPTION_CENTER_Z - 1.1]} />
      <PottedPlant position={[-halfWidth + 0.45, 0, depth / 2 - 0.5]} />
    </group>
  );
};
