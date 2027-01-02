import { InstancedMesh, Mesh, MeshStandardMaterial, type Object3D } from "three";

/**
 * Glass stays on its own, since what is seen through has to be drawn from back to front, and so does what is
 * mirrored, whose faces would turn inside out. What is merged already carries its colours in its points and may
 * move on its own, such as a person.
 */
export const canMerge = (object: Object3D): object is Mesh<Mesh["geometry"], MeshStandardMaterial> =>
  object instanceof Mesh &&
  !(object instanceof InstancedMesh) &&
  object.material instanceof MeshStandardMaterial &&
  !object.material.transparent &&
  !object.material.vertexColors &&
  object.material.map === null &&
  object.matrixWorld.determinant() > 0;
