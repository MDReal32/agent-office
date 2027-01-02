import { Matrix4, Mesh, type MeshStandardMaterial, type Object3D } from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";

import { bakeGeometry } from "./bake-geometry";
import { canMerge } from "./can-merge";
import { nameSurface } from "./name-surface";

const ignoreRaycast = () => {};

/**
 * Draws the meshes below `root` that share a surface as one and hides the originals, which still take the
 * clicks. Answers how to undo that.
 */
export const mergeMeshes = (root: Object3D) => {
  root.updateWorldMatrix(true, true);
  const toRoot = new Matrix4().copy(root.matrixWorld).invert();
  const surfaces = new Map<string, Mesh<Mesh["geometry"], MeshStandardMaterial>[]>();
  root.traverseVisible(object => {
    if (canMerge(object)) {
      const surface = nameSurface(object);
      surfaces.set(surface, [...(surfaces.get(surface) ?? []), object]);
    }
  });

  const merged = [...surfaces.values()]
    .filter(meshes => meshes.length > 1)
    .map(meshes => {
      const shapes = meshes.map(mesh =>
        bakeGeometry(mesh.geometry, new Matrix4().multiplyMatrices(toRoot, mesh.matrixWorld), mesh.material.color)
      );
      const [first] = meshes;
      const material = first.material.clone();
      material.color.set("white");
      material.vertexColors = true;
      const whole = new Mesh(mergeGeometries(shapes), material);
      whole.castShadow = first.castShadow;
      whole.receiveShadow = first.receiveShadow;
      whole.matrixAutoUpdate = false;
      whole.raycast = ignoreRaycast;
      for (const mesh of meshes) {
        mesh.visible = false;
      }

      return { whole, meshes };
    });
  root.add(...merged.map(({ whole }) => whole));

  return () => {
    for (const { whole, meshes } of merged) {
      root.remove(whole);
      whole.geometry.dispose();
      whole.material.dispose();
      for (const mesh of meshes) {
        mesh.visible = true;
      }
    }
  };
};
