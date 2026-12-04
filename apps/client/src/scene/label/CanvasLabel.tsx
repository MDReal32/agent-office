import { Billboard } from "@react-three/drei";
import { useEffect, useMemo } from "react";
import { CanvasTexture, SRGBColorSpace } from "three";

import { paintLabel } from "./paint-label";
import type { LabelLine } from "./types/label-line";
import type { LabelStyle } from "./types/label-style";

interface CanvasLabelProps {
  lines: LabelLine[];
  style: LabelStyle;
  bottom: [number, number, number];
  scale: number;
  drawOrder: number;
}

const ignoreRaycast = () => {};

/**
 * A label drawn inside the scene: its lines are painted onto a texture, shown on a plane that always
 * faces the camera, with its bottom edge at `bottom`. Being part of the scene, it shrinks with
 * distance and hides behind what stands in front of it. Clicks pass through it to what is behind.
 * Labels write no depth, so where two overlap the one with the higher `drawOrder` is drawn on top.
 */
export const CanvasLabel = ({ lines, style, bottom, scale, drawOrder }: CanvasLabelProps) => {
  const painted = useMemo(() => {
    const { canvas, width, height } = paintLabel(lines, style);
    const texture = new CanvasTexture(canvas);
    texture.colorSpace = SRGBColorSpace;
    texture.anisotropy = 8;

    return { texture, width: width * scale, height: height * scale };
  }, [lines, style, scale]);

  useEffect(() => () => painted.texture.dispose(), [painted]);

  const [x, y, z] = bottom;

  return (
    <Billboard position={[x, y + painted.height / 2, z]}>
      <mesh raycast={ignoreRaycast} renderOrder={drawOrder}>
        <planeGeometry args={[painted.width, painted.height]} />
        <meshBasicMaterial map={painted.texture} transparent depthWrite={false} toneMapped={false} />
      </mesh>
    </Billboard>
  );
};
