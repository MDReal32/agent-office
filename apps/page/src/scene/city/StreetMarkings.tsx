import { ENTRANCE_WIDTH } from "../const";
import { CITY_PALETTE, CROSSWALK_STRIPES, STREET_WIDTH } from "./const";

interface StreetMarkingsProps {
  blockWidth: number;
  blockDepth: number;
  entranceX: number;
}

/**
 * The paint on the four streets round the office's block: a centre line along each, and a zebra
 * crossing from the office's entrance over to the parking lot. The crossing's bars run with the
 * traffic and follow one another across the street, and the front centre line stops short of it.
 */
export const StreetMarkings = ({ blockWidth, blockDepth, entranceX }: StreetMarkingsProps) => {
  const frontZ = blockDepth / 2 + STREET_WIDTH / 2;
  const sideX = blockWidth / 2 + STREET_WIDTH / 2;
  const lineLength = blockWidth + STREET_WIDTH;
  const crossingGap = ENTRANCE_WIDTH / 2 + 1;
  const leftLength = lineLength / 2 + entranceX - crossingGap;
  const rightLength = lineLength / 2 - entranceX - crossingGap;
  const frontLine = [
    { x: -lineLength / 2 + leftLength / 2, length: leftLength },
    { x: lineLength / 2 - rightLength / 2, length: rightLength }
  ];
  const stripeZs = Array.from(
    { length: CROSSWALK_STRIPES },
    (_, index) => frontZ + (index - (CROSSWALK_STRIPES - 1) / 2) * 0.9
  );

  return (
    <group position={[0, -0.115, 0]}>
      <mesh position={[0, 0, -frontZ]}>
        <boxGeometry args={[lineLength, 0.01, 0.15]} />
        <meshStandardMaterial color={CITY_PALETTE.marking} />
      </mesh>
      {frontLine.map(({ x, length }) => (
        <mesh key={x} position={[x, 0, frontZ]}>
          <boxGeometry args={[length, 0.01, 0.15]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
      ))}
      {[-sideX, sideX].map(x => (
        <mesh key={x} position={[x, 0, 0]}>
          <boxGeometry args={[0.15, 0.01, blockDepth + STREET_WIDTH]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
      ))}
      {stripeZs.map(z => (
        <mesh key={z} position={[entranceX, 0.002, z]}>
          <boxGeometry args={[ENTRANCE_WIDTH, 0.01, 0.45]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
      ))}
    </group>
  );
};
