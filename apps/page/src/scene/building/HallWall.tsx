import { DOOR_WIDTH, PALETTE, PARTITION_HEIGHT, SKIRTING_HEIGHT } from "../const";
import type { DoorOpening } from "../types/door-opening";
import { GlassDoor } from "./GlassDoor";
import { GlassPartition } from "./GlassPartition";

interface HallWallProps {
  width: number;
  z: number;
  door: DoorOpening;
  frosted: boolean;
}

/**
 * A space's glass front onto the hall, along its own x axis, broken by its pair of glass doors.
 */
export const HallWall = ({ width, z, door, frosted }: HallWallProps) => {
  const leftLength = door.x - DOOR_WIDTH / 2 + width / 2;
  const rightLength = width / 2 - door.x - DOOR_WIDTH / 2;
  const segments = [
    { x: -width / 2 + leftLength / 2, length: leftLength },
    { x: width / 2 - rightLength / 2, length: rightLength }
  ];

  return (
    <group>
      {segments.map(({ x, length }) => (
        <GlassPartition
          key={x}
          length={length}
          height={PARTITION_HEIGHT}
          glazedFrom={SKIRTING_HEIGHT}
          baseColor={PALETTE.wallTrim}
          position={[x, 0, z]}
          frosted={frosted}
        />
      ))}
      <GlassDoor x={door.x} z={z} frosted={frosted} />
    </group>
  );
};
