import { useMemo } from "react";

import type { DeskState } from "../office-state/types/desk-state";
import { CanvasLabel } from "./label/CanvasLabel";
import {
  DESK_LABEL_BOTTOM,
  DESK_LABEL_SCALE,
  DESK_LABEL_STYLE,
  LABEL_DRAW_ORDER,
  SELECTED_DESK_LABEL_STYLE
} from "./label/const";
import { deskLabelLines } from "./label/desk-label-lines";

interface DeskLabelProps {
  desk: DeskState;
  selected: boolean;
}

const LABEL_BOTTOM: [number, number, number] = [0, DESK_LABEL_BOTTOM, 0.55];

export const DeskLabel = ({ desk, selected }: DeskLabelProps) => {
  const lines = useMemo(() => deskLabelLines(desk), [desk]);

  return (
    <CanvasLabel
      lines={lines}
      style={selected ? SELECTED_DESK_LABEL_STYLE : DESK_LABEL_STYLE}
      bottom={LABEL_BOTTOM}
      scale={DESK_LABEL_SCALE}
      drawOrder={LABEL_DRAW_ORDER.desk}
    />
  );
};
