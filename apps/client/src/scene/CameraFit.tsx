import { useThree } from "@react-three/fiber";
import { useEffect } from "react";
import { PerspectiveCamera } from "three";

import { CAMERA_ELEVATION } from "./const";
import { fitCameraDistance } from "./layout/fit-camera-distance";

interface CameraFitProps {
  width: number;
  depth: number;
}

/**
 * Moves the camera so the whole floor is in view whenever the floor or the canvas changes size. The
 * orbit controls keep looking at the origin, where the layout is centred.
 */
export const CameraFit = ({ width, depth }: CameraFitProps) => {
  const camera = useThree(state => state.camera);
  const invalidate = useThree(state => state.invalidate);
  const aspect = useThree(state => state.size.width / state.size.height);

  useEffect(() => {
    if (!(camera instanceof PerspectiveCamera)) {
      return;
    }

    const distance = fitCameraDistance(width, depth, camera.fov, aspect);
    camera.position.set(0, Math.sin(CAMERA_ELEVATION) * distance, Math.cos(CAMERA_ELEVATION) * distance);
    camera.lookAt(0, 0, 0);
    invalidate();
  }, [camera, aspect, width, depth, invalidate]);

  return null;
};
