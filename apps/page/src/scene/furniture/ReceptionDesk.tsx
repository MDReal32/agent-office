import { PALETTE } from "../const";
import { OfficeChair } from "./OfficeChair";
import { PottedPlant } from "./PottedPlant";

interface ReceptionDeskProps {
  width: number;
  depth: number;
}

/**
 * A counter facing the entrance with the receptionist's chair behind it, and a bench either side for
 * visitors, for a reception `width` by `depth` whose entrance is at -z and hall at +z.
 */
export const ReceptionDesk = ({ width, depth }: ReceptionDeskProps) => {
  const counterZ = depth / 2 - 1.8;

  return (
    <group>
      <mesh position={[0, 0.52, counterZ]} castShadow receiveShadow>
        <boxGeometry args={[3, 1.04, 0.5]} />
        <meshStandardMaterial color={PALETTE.deskTop} />
      </mesh>
      <mesh position={[0, 0.72, counterZ + 0.45]} castShadow receiveShadow>
        <boxGeometry args={[3, 0.06, 0.6]} />
        <meshStandardMaterial color={PALETTE.counter} />
      </mesh>
      <group position={[0, 0, counterZ + 1.05]}>
        <OfficeChair />
      </group>
      <PottedPlant position={[1.9, 0, counterZ]} />
      {[-1, 1].map(side => (
        <group key={side} position={[side * (width / 2 - 0.6), 0, -0.4]} rotation={[0, side * (Math.PI / 2), 0]}>
          <mesh position={[0, 0.22, 0]} castShadow>
            <boxGeometry args={[1.8, 0.44, 0.6]} />
            <meshStandardMaterial color={PALETTE.sofa} />
          </mesh>
          <mesh position={[0, 0.6, 0.26]} castShadow>
            <boxGeometry args={[1.8, 0.5, 0.12]} />
            <meshStandardMaterial color={PALETTE.sofa} />
          </mesh>
        </group>
      ))}
    </group>
  );
};
