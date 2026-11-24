import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { layoutFloorPlan } from "./layout-floor-plan";

const { rooms, occupants } = CAPTURED_FLOOR_PLAN;

describe("layoutFloorPlan", () => {
  const layouts = layoutFloorPlan(rooms, occupants);

  it("lays out every room once, in the floor plan's order", () => {
    expect(layouts.map(({ room }) => room.id)).toEqual(rooms.map(({ id }) => id));
  });

  it("gives every occupant a desk inside their own room", () => {
    const desks = layouts.flatMap(layout =>
      layout.desks.map(desk => ({
        ...desk,
        inside: Math.abs(desk.x - layout.x) < layout.width / 2 && Math.abs(desk.z - layout.z) < layout.depth / 2
      }))
    );

    expect(desks.map(({ occupantId }) => occupantId).sort()).toEqual(occupants.map(({ id }) => id).sort());
    expect(desks.every(({ inside }) => inside)).toBe(true);
  });

  it("never lets two rooms overlap", () => {
    const overlapping = layouts.flatMap((first, index) =>
      layouts
        .slice(index + 1)
        .filter(
          second =>
            Math.abs(first.x - second.x) < (first.width + second.width) / 2 &&
            Math.abs(first.z - second.z) < (first.depth + second.depth) / 2
        )
    );

    expect(overlapping).toEqual([]);
  });

  it("centres the office on the origin", () => {
    const left = Math.min(...layouts.map(({ x, width }) => x - width / 2));
    const right = Math.max(...layouts.map(({ x, width }) => x + width / 2));
    const back = Math.min(...layouts.map(({ z, depth }) => z - depth / 2));
    const front = Math.max(...layouts.map(({ z, depth }) => z + depth / 2));

    expect(left + right).toBeCloseTo(0);
    expect(back + front).toBeCloseTo(0);
  });

  it("gives an occupant of an unlisted room no desk", () => {
    const stray = layoutFloorPlan(rooms, [{ id: "ghost", kind: "agent", roomId: "nowhere", department: null }]);

    expect(stray.flatMap(({ desks }) => desks)).toEqual([]);
  });
});
