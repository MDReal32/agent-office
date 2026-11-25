import { MULLION_SPACING, PALETTE, WALL_THICKNESS } from "../const";

interface GlassPartitionProps {
  length: number;
  height: number;
  glazedFrom: number;
  baseColor: string;
  position: [number, number, number];
  rotationY?: number;
  frosted?: boolean;
}

/**
 * A wall along its own x axis: solid up to `glazedFrom`, glass above it to `height`, in an aluminium
 * frame with a mullion about every `MULLION_SPACING`. Frosted glass hides what is behind it.
 */
export const GlassPartition = ({
  length,
  height,
  glazedFrom,
  baseColor,
  position,
  rotationY = 0,
  frosted = false
}: GlassPartitionProps) => {
  const panes = Math.max(1, Math.round(length / MULLION_SPACING));
  const mullionXs = Array.from({ length: panes + 1 }, (_, index) => -length / 2 + (length / panes) * index);
  const glassHeight = height - glazedFrom;

  return (
    <group position={position} rotation={[0, rotationY, 0]}>
      <mesh position={[0, glazedFrom / 2, 0]} castShadow receiveShadow>
        <boxGeometry args={[length, glazedFrom, WALL_THICKNESS]} />
        <meshStandardMaterial color={baseColor} />
      </mesh>
      <mesh position={[0, glazedFrom + glassHeight / 2, 0]}>
        <boxGeometry args={[length, glassHeight, 0.03]} />
        <meshStandardMaterial
          color={frosted ? PALETTE.frosted : PALETTE.glass}
          transparent
          opacity={frosted ? 0.8 : 0.16}
          roughness={0.05}
          depthWrite={false}
        />
      </mesh>
      {[glazedFrom, height].map(y => (
        <mesh key={y} position={[0, y, 0]} castShadow>
          <boxGeometry args={[length, 0.06, 0.08]} />
          <meshStandardMaterial color={PALETTE.aluminium} metalness={0.5} roughness={0.4} />
        </mesh>
      ))}
      {mullionXs.map(x => (
        <mesh key={x} position={[x, glazedFrom + glassHeight / 2, 0]}>
          <boxGeometry args={[0.05, glassHeight, 0.07]} />
          <meshStandardMaterial color={PALETTE.aluminium} metalness={0.5} roughness={0.4} />
        </mesh>
      ))}
    </group>
  );
};
