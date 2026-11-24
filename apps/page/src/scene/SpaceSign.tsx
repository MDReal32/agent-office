import { Html } from "@react-three/drei";
import type { RefObject } from "react";

interface SpaceSignProps {
  name: string;
  position: [number, number, number];
  labelLayer: RefObject<HTMLElement>;
}

/**
 * The name plate a room or shared space shows in the hall, in front of the middle of its hall wall.
 */
export const SpaceSign = ({ name, position, labelLayer }: SpaceSignProps) => (
  <Html portal={labelLayer} position={position} center distanceFactor={30} zIndexRange={[10, 0]}>
    <div className="pointer-events-none select-none whitespace-nowrap rounded-md bg-slate-900/80 px-3 py-1 text-lg font-semibold tracking-wide text-slate-200 uppercase">
      {name}
    </div>
  </Html>
);
