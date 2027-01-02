import { BoxGeometry, Group, IcosahedronGeometry, Mesh, MeshStandardMaterial, Raycaster, Vector3 } from "three";
import { describe, expect, it } from "vitest";

import { mergeMeshes } from "./merge-meshes";

const box = (color: string, x: number, options: { transparent?: boolean; roughness?: number } = {}) => {
  const mesh = new Mesh(new BoxGeometry(1, 1, 1), new MeshStandardMaterial({ color, ...options }));
  mesh.position.x = x;

  return mesh;
};

const room = (...meshes: Mesh[]) => {
  const root = new Group().add(...meshes);
  root.position.set(0, 0, 10);

  return root;
};

const drawn = (root: Group) =>
  root.children.filter((child): child is Mesh<BoxGeometry, MeshStandardMaterial> => child.visible);

describe("mergeMeshes", () => {
  it("draws meshes of one surface as one, each where it stands and in its own colour", () => {
    const root = room(box("red", -3), box("blue", 3));
    mergeMeshes(root);

    const [whole, ...others] = drawn(root);
    expect(others).toEqual([]);
    whole.geometry.computeBoundingBox();
    expect(whole.geometry.boundingBox?.min.toArray()).toEqual([-3.5, -0.5, -0.5]);
    expect(whole.geometry.boundingBox?.max.toArray()).toEqual([3.5, 0.5, 0.5]);
    const colors = whole.geometry.getAttribute("color");
    expect([colors.getX(0), colors.getZ(0)]).toEqual([1, 0]);
    expect([colors.getX(colors.count - 1), colors.getZ(colors.count - 1)]).toEqual([0, 1]);
  });

  it("joins shapes with and without an index", () => {
    const crown = new Mesh(new IcosahedronGeometry(1), new MeshStandardMaterial());
    const root = room(box("red", 0), crown);
    mergeMeshes(root);

    expect(drawn(root)).toHaveLength(1);
  });

  it("leaves glass, other surfaces and what throws a shadow apart", () => {
    const caster = box("red", 4);
    caster.castShadow = true;
    const root = room(
      box("red", 0),
      box("red", 1),
      box("red", 2, { transparent: true }),
      box("red", 3, { roughness: 0.2 }),
      caster
    );
    mergeMeshes(root);

    expect(drawn(root)).toHaveLength(4);
  });

  it("still finds what was clicked, and only once", () => {
    const left = box("red", -3);
    const root = room(left, box("red", 3));
    mergeMeshes(root);

    const hits = new Raycaster(new Vector3(-3, 0, 20), new Vector3(0, 0, -1)).intersectObject(root);
    expect(new Set(hits.map(({ object }) => object))).toEqual(new Set([left]));
  });

  it("leaves a part that is merged already as it is", () => {
    const person = new Group().add(box("red", 0), box("blue", 1));
    mergeMeshes(person);
    const [figure] = drawn(person);
    const root = new Group().add(person, box("green", 3), box("yellow", 4));
    mergeMeshes(root);

    expect(drawn(person)).toEqual([figure]);
    expect(root.children.filter(child => child instanceof Mesh && child.visible)).toHaveLength(1);
  });

  it("puts everything back", () => {
    const root = room(box("red", -3), box("blue", 3));
    mergeMeshes(root)();

    expect(drawn(root)).toHaveLength(2);
    expect(root.children).toHaveLength(2);
  });
});
