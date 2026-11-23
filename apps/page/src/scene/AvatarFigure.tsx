import { useFrame } from "@react-three/fiber";
import { useRef } from "react";
import type { Group } from "three";

interface AvatarFigureProps {
  color: string;
  working: boolean;
}

export const AvatarFigure = ({ color, working }: AvatarFigureProps) => {
  const figure = useRef<Group>(null);

  useFrame(({ clock }) => {
    if (!figure.current) {
      return;
    }
    figure.current.position.y = working ? Math.abs(Math.sin(clock.elapsedTime * 5)) * 0.12 : 0;
  });

  return (
    <group ref={figure}>
      <mesh position={[0, 0.6, 0]} castShadow>
        <capsuleGeometry args={[0.26, 0.5, 6, 12]} />
        <meshStandardMaterial color={color} />
      </mesh>
      <mesh position={[0, 1.25, 0]} castShadow>
        <sphereGeometry args={[0.22, 20, 20]} />
        <meshStandardMaterial color="#e2e8f0" />
      </mesh>
    </group>
  );
};
