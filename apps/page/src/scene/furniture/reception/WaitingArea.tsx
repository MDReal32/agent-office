import { PALETTE } from "../../const";
import { Armchair } from "./Armchair";
import { RECEPTION_PALETTE } from "./const";

const CHAIR_ENDS = [-1, 1] as const;

/**
 * Where visitors wait, with the wall at -x and the walk at +x: a sofa against the wall facing the
 * walk, a coffee table in front of it, and an armchair at either end of the table turned towards it,
 * all on one rug.
 */
export const WaitingArea = () => (
  <group>
    <mesh position={[0.95, 0.012, 0]} receiveShadow>
      <boxGeometry args={[2.1, 0.024, 3.4]} />
      <meshStandardMaterial color={RECEPTION_PALETTE.rug} roughness={1} />
    </mesh>
    <group position={[0.45, 0, 0]} rotation={[0, -Math.PI / 2, 0]}>
      <mesh position={[0, 0.22, 0]} castShadow>
        <boxGeometry args={[2.2, 0.44, 0.8]} />
        <meshStandardMaterial color={PALETTE.sofa} />
      </mesh>
      <mesh position={[0, 0.66, 0.32]} castShadow>
        <boxGeometry args={[2.2, 0.5, 0.16]} />
        <meshStandardMaterial color={PALETTE.sofa} />
      </mesh>
      {CHAIR_ENDS.map(side => (
        <mesh key={side} position={[side * 1.05, 0.5, 0]} castShadow>
          <boxGeometry args={[0.14, 0.2, 0.8]} />
          <meshStandardMaterial color={PALETTE.sofa} />
        </mesh>
      ))}
    </group>
    <mesh position={[1.4, 0.36, 0]} castShadow>
      <boxGeometry args={[0.6, 0.04, 1.1]} />
      <meshStandardMaterial color={PALETTE.deskTop} />
    </mesh>
    <mesh position={[1.4, 0.17, 0]}>
      <boxGeometry args={[0.45, 0.34, 0.9]} />
      <meshStandardMaterial color={PALETTE.deskLeg} />
    </mesh>
    {CHAIR_ENDS.map(side => (
      <group key={side} position={[1.4, 0, side * 1.25]} rotation={[0, side > 0 ? 0 : Math.PI, 0]}>
        <Armchair />
      </group>
    ))}
  </group>
);
