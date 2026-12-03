import type { PersonLook } from "@example-org/office-api";

import { AVATAR_SIDES, BEARD, EYE_COLOR, GLASSES_COLOR, HEAD_CENTER } from "./const";

interface AvatarFaceProps {
  look: PersonLook;
}

const EYE_Y = HEAD_CENTER[1] + 0.02;

/**
 * Eyes, and the glasses and beard a look asks for.
 */
export const AvatarFace = ({ look }: AvatarFaceProps) => (
  <group>
    {AVATAR_SIDES.map(side => (
      <mesh key={side} position={[side * 0.058, EYE_Y, -0.105]}>
        <sphereGeometry args={[0.02, 8, 8]} />
        <meshStandardMaterial color={EYE_COLOR} />
      </mesh>
    ))}
    {look.glasses && (
      <group position={[0, EYE_Y, -0.128]}>
        {AVATAR_SIDES.map(side => (
          <mesh key={side} position={[side * 0.062, 0, 0]}>
            <torusGeometry args={[0.042, 0.009, 6, 16]} />
            <meshStandardMaterial color={GLASSES_COLOR} />
          </mesh>
        ))}
        <mesh>
          <boxGeometry args={[0.04, 0.01, 0.01]} />
          <meshStandardMaterial color={GLASSES_COLOR} />
        </mesh>
      </group>
    )}
    {look.beard && (
      <mesh position={HEAD_CENTER} rotation={[0.25, 0, 0]} castShadow>
        <sphereGeometry args={BEARD} />
        <meshStandardMaterial color={look.hairColor} />
      </mesh>
    )}
  </group>
);
