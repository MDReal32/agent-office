import { CITY_PALETTE, CROSSWALK_STRIPES, STREET_WIDTH } from "./const";

interface StreetMarkingsProps {
  blockWidth: number;
  blockDepth: number;
  entranceX: number;
}

/**
 * The paint on the four streets round the office's block: a centre line along each, and a zebra
 * crossing from the office's entrance over to the parking lot.
 */
export const StreetMarkings = ({ blockWidth, blockDepth, entranceX }: StreetMarkingsProps) => {
  const frontZ = blockDepth / 2 + STREET_WIDTH / 2;
  const sideX = blockWidth / 2 + STREET_WIDTH / 2;
  const stripes = Array.from(
    { length: CROSSWALK_STRIPES },
    (_, index) => entranceX + (index - (CROSSWALK_STRIPES - 1) / 2) * 0.9
  );

  return (
    <group position={[0, -0.115, 0]}>
      {[-frontZ, frontZ].map(z => (
        <mesh key={z} position={[0, 0, z]}>
          <boxGeometry args={[blockWidth + STREET_WIDTH, 0.01, 0.15]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
      ))}
      {[-sideX, sideX].map(x => (
        <mesh key={x} position={[x, 0, 0]}>
          <boxGeometry args={[0.15, 0.01, blockDepth + STREET_WIDTH]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
      ))}
      {stripes.map(x => (
        <mesh key={x} position={[x, 0.002, frontZ]}>
          <boxGeometry args={[0.5, 0.01, STREET_WIDTH - 1.2]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
      ))}
    </group>
  );
};
