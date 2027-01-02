import type { Mesh, MeshStandardMaterial } from "three";

/**
 * All that has to be equal for two meshes to be drawn as one. Their colours may differ.
 */
export const nameSurface = ({ material, castShadow, receiveShadow }: Mesh<Mesh["geometry"], MeshStandardMaterial>) =>
  [
    castShadow,
    receiveShadow,
    material.roughness,
    material.metalness,
    material.emissive.getHex(),
    material.emissiveIntensity,
    material.flatShading,
    material.side
  ].join(" ");
