import { useThree } from "@react-three/fiber";
import { useEffect } from "react";

/**
 * The sun's shadows depend on what stands in the office, not on where the camera is, so the shadow map isn't
 * redrawn on every frame. Whatever throws one asks for it when it comes, changes or goes.
 */
export const ShadowRefresh = () => {
  const gl = useThree(state => state.gl);
  const invalidate = useThree(state => state.invalidate);

  useEffect(() => {
    gl.shadowMap.autoUpdate = false;
    gl.shadowMap.needsUpdate = true;
    invalidate();
  }, [gl, invalidate]);

  return null;
};
