import type { Gender, PersonLook } from "@example-org/office-api";

import { AVATAR_SIDES, SHOE_COLOR, TORSO_SCALE } from "./const";

interface AvatarBodyProps {
  look: PersonLook;
  gender: Gender | null;
}

/**
 * Torso and arms in the top's colour, reaching forward to the keyboard, and legs in the bottom's
 * colour, thighs along the seat and shins down to the floor.
 */
export const AvatarBody = ({ look, gender }: AvatarBodyProps) => {
  const torsoScale = TORSO_SCALE[gender ?? "male"];
  const shoulderX = 0.25 * torsoScale[0];

  return (
    <group>
      <mesh position={[0, 0.82, 0.06]} scale={torsoScale} castShadow>
        <capsuleGeometry args={[0.19, 0.22, 6, 14]} />
        <meshStandardMaterial color={look.top} />
      </mesh>
      {AVATAR_SIDES.map(side => (
        <group key={side}>
          <mesh position={[side * (shoulderX - 0.015), 0.88, -0.13]} rotation={[0.84, 0, 0]} castShadow>
            <capsuleGeometry args={[0.065, 0.28, 4, 10]} />
            <meshStandardMaterial color={look.top} />
          </mesh>
          <mesh position={[side * (shoulderX - 0.03), 0.76, -0.29]}>
            <sphereGeometry args={[0.06, 12, 10]} />
            <meshStandardMaterial color={look.skin} />
          </mesh>
          <mesh position={[side * 0.1, 0.57, -0.14]} castShadow>
            <boxGeometry args={[0.16, 0.14, 0.44]} />
            <meshStandardMaterial color={look.bottom} />
          </mesh>
          <mesh position={[side * 0.1, 0.3, -0.33]} castShadow>
            <boxGeometry args={[0.14, 0.44, 0.14]} />
            <meshStandardMaterial color={look.bottom} />
          </mesh>
          <mesh position={[side * 0.1, 0.06, -0.38]}>
            <boxGeometry args={[0.15, 0.08, 0.24]} />
            <meshStandardMaterial color={SHOE_COLOR} />
          </mesh>
        </group>
      ))}
    </group>
  );
};
