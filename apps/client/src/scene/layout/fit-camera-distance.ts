import { CAMERA_ELEVATION, CAMERA_MARGIN } from "../const";

/**
 * How far from the origin the camera must sit, looking down at `CAMERA_ELEVATION`, for a floor of
 * this width and depth to fill the view without being cut off on either axis.
 */
export const fitCameraDistance = (width: number, depth: number, fovDegrees: number, aspect: number) => {
  const halfVertical = (fovDegrees * Math.PI) / 360;
  const halfHorizontal = Math.atan(Math.tan(halfVertical) * aspect);
  const forWidth = width / 2 / Math.tan(halfHorizontal);
  const forDepth = ((depth / 2) * Math.sin(CAMERA_ELEVATION)) / Math.tan(halfVertical);
  return Math.max(forWidth, forDepth) * CAMERA_MARGIN;
};
