import { Html } from "@react-three/drei";
import type { RefObject } from "react";

import type { DeskState } from "../office-state/types/desk-state";
import { formatDeskDepartment } from "./format-desk-department";
import { formatDeskName } from "./format-desk-name";

interface DeskLabelProps {
  desk: DeskState;
  selected: boolean;
  labelLayer: RefObject<HTMLElement>;
}

export const DeskLabel = ({ desk, selected, labelLayer }: DeskLabelProps) => {
  const activity = desk.status === "working" ? (desk.tool ?? "thinking") : null;
  const department = formatDeskDepartment(desk.occupant);

  return (
    <Html portal={labelLayer} position={[0, 2.1, 0]} center distanceFactor={28} zIndexRange={[20, 10]}>
      <div
        className={`pointer-events-none flex select-none flex-col items-center gap-1 whitespace-nowrap rounded-lg px-2.5 py-1 text-sm text-slate-100 ${selected ? "bg-sky-700/90" : "bg-slate-900/85"}`}
      >
        {department && <span className="text-[10px] font-semibold tracking-wide text-slate-400">{department}</span>}
        <span className="font-medium">{formatDeskName(desk.occupant)}</span>
        {activity && <span className="text-xs text-amber-300">{activity}</span>}
        {desk.refusedTool && <span className="text-xs text-red-300">refused {desk.refusedTool}</span>}
      </div>
    </Html>
  );
};
