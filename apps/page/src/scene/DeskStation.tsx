import type { ThreeEvent } from "@react-three/fiber";
import type { RefObject } from "react";

import type { DeskState } from "../office-state/types/desk-state";
import { AvatarFigure } from "./AvatarFigure";
import { DeskLabel } from "./DeskLabel";
import { deskColor } from "./desk-color";
import type { DeskLayout } from "./types/desk-layout";

interface DeskStationProps {
  layout: DeskLayout;
  desk: DeskState;
  selected: boolean;
  onSelect: (occupantId: string) => void;
  labelLayer: RefObject<HTMLElement>;
}

export const DeskStation = ({ layout, desk, selected, onSelect, labelLayer }: DeskStationProps) => {
  const color = deskColor(desk);
  const working = desk.status === "working";

  const select = (event: ThreeEvent<MouseEvent>) => {
    event.stopPropagation();
    onSelect(desk.occupant.id);
  };

  return (
    <group
      position={[layout.x, 0, layout.z]}
      onClick={select}
      onPointerOver={() => {
        document.body.style.cursor = "pointer";
      }}
      onPointerOut={() => {
        document.body.style.cursor = "";
      }}
    >
      {selected && (
        <mesh position={[0, 0.05, 0.2]} rotation={[-Math.PI / 2, 0, 0]}>
          <ringGeometry args={[1.15, 1.3, 48]} />
          <meshBasicMaterial color="#38bdf8" />
        </mesh>
      )}
      <mesh position={[0, 0.38, -0.35]} castShadow receiveShadow>
        <boxGeometry args={[1.8, 0.76, 0.9]} />
        <meshStandardMaterial color="#475569" />
      </mesh>
      <mesh position={[0, 1.05, -0.6]} castShadow>
        <boxGeometry args={[0.9, 0.55, 0.06]} />
        <meshStandardMaterial color="#0f172a" emissive={color} emissiveIntensity={working ? 1.4 : 0.35} />
      </mesh>
      <group position={[0, 0, 0.55]}>
        <AvatarFigure color={color} working={working} />
      </group>
      <DeskLabel desk={desk} selected={selected} labelLayer={labelLayer} />
    </group>
  );
};
