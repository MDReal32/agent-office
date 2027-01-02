import { BufferAttribute, type BufferGeometry, type Color, type Matrix4 } from "three";

/**
 * A copy of a mesh's shape where the mesh stands, which carries the mesh's colour in its points.
 */
export const bakeGeometry = (geometry: BufferGeometry, matrix: Matrix4, color: Color) => {
  const baked = geometry.clone().applyMatrix4(matrix);
  const count = baked.getAttribute("position").count;
  for (const name of Object.keys(baked.attributes)) {
    if (name !== "position" && name !== "normal") {
      baked.deleteAttribute(name);
    }
  }
  if (!baked.index) {
    baked.setIndex(Array.from({ length: count }, (_, point) => point));
  }
  const colors = new Float32Array(count * 3);
  for (let point = 0; point < count; point++) {
    color.toArray(colors, point * 3);
  }

  return baked.setAttribute("color", new BufferAttribute(colors, 3));
};
