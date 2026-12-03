import { useMemo } from "react";

import { CanvasLabel } from "./label/CanvasLabel";
import { LABEL_COLOR, LABEL_DRAW_ORDER, SIGN_BOTTOM, SIGN_SCALE, SIGN_STYLE } from "./label/const";

interface SpaceSignProps {
  name: string;
  x: number;
  z: number;
}

/**
 * The name plate a room or shared space hangs over the middle of its hall wall.
 */
export const SpaceSign = ({ name, x, z }: SpaceSignProps) => {
  const lines = useMemo(
    () => [{ text: name.toUpperCase(), fontSize: 18, fontWeight: 600, color: LABEL_COLOR.sign, letterSpacing: 0.8 }],
    [name]
  );

  return (
    <CanvasLabel
      lines={lines}
      style={SIGN_STYLE}
      bottom={[x, SIGN_BOTTOM, z]}
      scale={SIGN_SCALE}
      drawOrder={LABEL_DRAW_ORDER.sign}
    />
  );
};
