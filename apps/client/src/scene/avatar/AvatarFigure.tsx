import type { Gender, PersonLook } from "@agent-office/api";
import { useFrame } from "@react-three/fiber";
import { useRef } from "react";
import type { Group } from "three";

import { AvatarShape } from "./AvatarShape";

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
      <AvatarShape look={look} gender={gender} />
    </group>
  );
};
