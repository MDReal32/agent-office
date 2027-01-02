import type { ThreeEvent } from "@react-three/fiber";
import { memo, useMemo } from "react";

import type { DeskState } from "../office-state/types/desk-state";
import { AvatarFigure } from "./avatar/AvatarFigure";
import { figureOfOccupant } from "./avatar/figure-of-occupant";
import { CHAIR_POSITION, DESK_POSITION } from "./const";
import { DeskFurniture } from "./DeskFurniture";
import { DeskLabel } from "./DeskLabel";
import { deskColor } from "./desk-color";
import { DeskScreen } from "./furniture/DeskScreen";
import type { DeskLayout } from "./types/desk-layout";

interface DeskStationProps {
  layout: DeskLayout;
  desk: DeskState;
  selected: boolean;
  onSelect: (occupantId: string) => void;
}

export const DeskStation = memo(({ layout, desk, selected, onSelect }: DeskStationProps) => {
  const color = deskColor(desk);
  const working = desk.status === "working";
  const figure = useMemo(() => figureOfOccupant(desk.occupant), [desk.occupant]);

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
      <DeskFurniture />
      <group position={DESK_POSITION}>
        <DeskScreen color={color} working={working} />
      </group>
      <group position={CHAIR_POSITION}>
        {desk.present && <AvatarFigure look={figure.look} gender={figure.gender} working={working} />}
      </group>
      <DeskLabel desk={desk} selected={selected} />
    </group>
  );
});
