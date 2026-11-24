import { DOOR_WIDTH } from "../const";
import type { DoorOpening } from "../types/door-opening";
import { PartitionWall } from "./PartitionWall";

interface HallWallProps {
  width: number;
  z: number;
  door: DoorOpening;
}

/**
 * A space's wall along the hall, along its own x axis, broken by its door.
 */
export const HallWall = ({ width, z, door }: HallWallProps) => {
  const leftLength = door.x - DOOR_WIDTH / 2 + width / 2;
  const rightLength = width / 2 - door.x - DOOR_WIDTH / 2;

  return (
    <group>
      <PartitionWall length={leftLength} position={[-width / 2 + leftLength / 2, 0, z]} />
      <PartitionWall length={rightLength} position={[width / 2 - rightLength / 2, 0, z]} />
    </group>
  );
};
