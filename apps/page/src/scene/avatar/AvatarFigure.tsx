import type { Gender, PersonLook } from "@example-org/office-api";
import { useFrame } from "@react-three/fiber";
import { useRef } from "react";
import type { Group } from "three";

import { AvatarBody } from "./AvatarBody";
import { AvatarFace } from "./AvatarFace";
import { AvatarHair } from "./AvatarHair";
import { HEAD_CENTER, HEAD_RADIUS } from "./const";

interface AvatarFigureProps {
  look: PersonLook;
  gender: Gender | null;
  working: boolean;
}

export const AvatarFigure = ({ look, gender, working }: AvatarFigureProps) => {
  const figure = useRef<Group>(null);

  useFrame(({ clock }) => {
    if (!figure.current) {
      return;
    }
    figure.current.position.y = working ? Math.abs(Math.sin(clock.elapsedTime * 5)) * 0.06 : 0;
  });

  return (
    <group ref={figure}>
      <AvatarBody look={look} gender={gender} />
      <mesh position={HEAD_CENTER} castShadow>
        <sphereGeometry args={[HEAD_RADIUS, 24, 20]} />
        <meshStandardMaterial color={look.skin} />
      </mesh>
      <AvatarFace look={look} />
      <AvatarHair look={look} />
    </group>
  );
};
