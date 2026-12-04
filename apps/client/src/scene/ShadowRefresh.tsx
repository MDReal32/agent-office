import { useThree } from "@react-three/fiber";
import { useEffect } from "react";

/**
 * The sun's shadows depend on what stands in the office, not on where the camera is, so the shadow map
 * is redrawn after each render of the office instead of on every frame of a camera move.
 */
export const ShadowRefresh = () => {
  const gl = useThree(state => state.gl);
  const invalidate = useThree(state => state.invalidate);

  useEffect(() => {
    gl.shadowMap.autoUpdate = false;
    gl.shadowMap.needsUpdate = true;
    invalidate();
  });

  return null;
};
