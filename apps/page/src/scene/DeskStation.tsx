import type { ThreeEvent } from "@react-three/fiber";
import type { RefObject } from "react";

import type { DeskState } from "../office-state/types/desk-state";
import { AvatarFigure } from "./avatar/AvatarFigure";
import { lookOfOccupant } from "./avatar/look-of-occupant";
import { DeskLabel } from "./DeskLabel";
import { deskColor } from "./desk-color";
import { OfficeChair } from "./furniture/OfficeChair";
import { OfficeDesk } from "./furniture/OfficeDesk";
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
      rotation={[0, layout.rotation, 0]}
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
      <group position={[0, 0.04, -0.35]}>
        <OfficeDesk screenColor={color} working={working} />
      </group>
      <group position={[0, 0.04, 0.55]}>
        <OfficeChair />
        <AvatarFigure
          look={lookOfOccupant(desk.occupant, color)}
          gender={desk.occupant.person?.gender ?? null}
          working={working}
        />
      </group>
      <DeskLabel desk={desk} selected={selected} labelLayer={labelLayer} />
    </group>
  );
};
