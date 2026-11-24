import { PALETTE, STALL_WIDTH } from "../const";

interface RestroomStallsProps {
  width: number;
  depth: number;
  vanitySide: number;
}

const STALL_DEPTH = 1.6;

/**
 * A row of stalls along the back wall, as many as fit, and a vanity with basins on the side wall
 * `vanitySide` (-1 or 1) points at, for restrooms `width` by `depth` with their door at +z.
 */
export const RestroomStalls = ({ width, depth, vanitySide }: RestroomStallsProps) => {
  const stalls = Math.max(1, Math.floor((width - 0.4) / STALL_WIDTH));
  const stallXs = Array.from({ length: stalls }, (_, index) => (index - (stalls - 1) / 2) * STALL_WIDTH);
  const dividerXs = Array.from({ length: stalls + 1 }, (_, index) => (index - stalls / 2) * STALL_WIDTH);
  const backZ = -depth / 2;
  const vanityLength = Math.min(depth - STALL_DEPTH - 1.6, 2.4);
  const vanityZ = backZ + STALL_DEPTH + 0.6 + vanityLength / 2;

  return (
    <group>
      {dividerXs.map(x => (
        <mesh key={x} position={[x, 0.5, backZ + STALL_DEPTH / 2]} castShadow>
          <boxGeometry args={[0.06, 1, STALL_DEPTH]} />
          <meshStandardMaterial color={PALETTE.wallTrim} />
        </mesh>
      ))}
      {stallXs.map(x => (
        <group key={x} position={[x, 0, 0]}>
          <mesh position={[0, 0.5, backZ + STALL_DEPTH]} castShadow>
            <boxGeometry args={[STALL_WIDTH - 0.5, 1, 0.05]} />
            <meshStandardMaterial color={PALETTE.wallTrim} />
          </mesh>
          <mesh position={[0, 0.2, backZ + 0.5]} castShadow>
            <boxGeometry args={[0.42, 0.4, 0.6]} />
            <meshStandardMaterial color={PALETTE.tile} />
          </mesh>
          <mesh position={[0, 0.5, backZ + 0.18]} castShadow>
            <boxGeometry args={[0.5, 0.4, 0.2]} />
            <meshStandardMaterial color={PALETTE.tile} />
          </mesh>
        </group>
      ))}
      {vanityLength > 0.8 && (
        <mesh position={[vanitySide * (width / 2 - 0.35), 0.42, vanityZ]} castShadow receiveShadow>
          <boxGeometry args={[0.55, 0.84, vanityLength]} />
          <meshStandardMaterial color={PALETTE.counter} />
        </mesh>
      )}
    </group>
  );
};
