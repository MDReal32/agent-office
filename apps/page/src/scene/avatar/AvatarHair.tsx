import type { PersonLook } from "@example-org/office-api";

import { CURL_ANGLES, CURLY_HAIR_CAP, HEAD_CENTER, SMOOTH_HAIR_CAP } from "./const";

interface AvatarHairProps {
  look: PersonLook;
}

const [HEAD_X, HEAD_Y, HEAD_Z] = HEAD_CENTER;

/**
 * Every style but bald starts from a cap over the top of the head, tipped back so the forehead shows,
 * and adds what makes it that style behind or above it.
 */
export const AvatarHair = ({ look }: AvatarHairProps) => {
  if (look.hair === "bald") {
    return null;
  }

  const curly = look.hair === "curly";
  const material = <meshStandardMaterial color={look.hairColor} flatShading={curly} />;

  return (
    <group>
      <mesh position={HEAD_CENTER} rotation={[0.35, 0, 0]} castShadow>
        <sphereGeometry args={curly ? CURLY_HAIR_CAP : SMOOTH_HAIR_CAP} />
        {material}
      </mesh>
      {look.hair === "long" && (
        <mesh position={[HEAD_X, HEAD_Y - 0.14, HEAD_Z + 0.13]} castShadow>
          <boxGeometry args={[0.34, 0.34, 0.12]} />
          {material}
        </mesh>
      )}
      {look.hair === "ponytail" && (
        <mesh position={[HEAD_X, HEAD_Y - 0.08, HEAD_Z + 0.2]} rotation={[0.35, 0, 0]} castShadow>
          <capsuleGeometry args={[0.05, 0.2, 4, 10]} />
          {material}
        </mesh>
      )}
      {look.hair === "bun" && (
        <mesh position={[HEAD_X, HEAD_Y + 0.15, HEAD_Z + 0.08]} castShadow>
          <sphereGeometry args={[0.085, 16, 12]} />
          {material}
        </mesh>
      )}
      {curly &&
        CURL_ANGLES.map(angle => (
          <mesh
            key={angle}
            position={[HEAD_X + Math.sin(angle) * 0.16, HEAD_Y + 0.02, HEAD_Z + Math.cos(angle) * 0.16]}
            castShadow
          >
            <icosahedronGeometry args={[0.065, 0]} />
            {material}
          </mesh>
        ))}
    </group>
  );
};
