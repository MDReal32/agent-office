import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { ENTRANCE_GAP, HALL_WIDTH } from "../const";
import { layoutFloorPlan } from "./layout-floor-plan";
import { measureOffice } from "./measure-office";

const { rooms, occupants } = CAPTURED_FLOOR_PLAN;

describe("layoutFloorPlan", () => {
  const layouts = layoutFloorPlan(rooms, occupants);
  const backRow = layouts.filter(({ rotation }) => rotation === 0);
  const frontRow = layouts.filter(({ rotation }) => rotation !== 0);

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

  it("puts rooms on both sides of the hall, every door on it", () => {
    const hallBack = Math.max(...backRow.map(({ z, depth }) => z + depth / 2));
    const hallFront = Math.min(...frontRow.map(({ z, depth }) => z - depth / 2));

    expect(backRow.length).toBeGreaterThan(0);
    expect(frontRow.length).toBeGreaterThan(0);
    expect(backRow.every(({ z, depth }) => z + depth / 2 === hallBack)).toBe(true);
    expect(frontRow.every(({ z, depth }) => z - depth / 2 === hallFront)).toBe(true);
    expect(hallFront - hallBack).toBeCloseTo(HALL_WIDTH);
  });

  it("keeps the front row clear of the entrance", () => {
    const nearestEdge = Math.min(...frontRow.map(({ x, width }) => Math.abs(x) - width / 2));

    expect(nearestEdge).toBeCloseTo(ENTRANCE_GAP / 2);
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

  it("never stacks two desks on one spot", () => {
    const desks = layouts.flatMap(({ desks: placed }) => placed);
    const crowded = desks.flatMap((first, index) =>
      desks.slice(index + 1).filter(second => Math.hypot(first.x - second.x, first.z - second.z) < 1.5)
    );

    expect(crowded).toEqual([]);
  });

  it("centres the floor on the origin", () => {
    const { width, depth } = measureOffice(layouts);
    const back = Math.min(...layouts.map(({ z, depth: roomDepth }) => z - roomDepth / 2));

    expect(back).toBeCloseTo(-depth / 2);
    expect(layouts.every(({ x, width: roomWidth }) => Math.abs(x) + roomWidth / 2 <= width / 2 + 1e-9)).toBe(true);
  });

  it("gives an occupant of an unlisted room no desk", () => {
    const stray = layoutFloorPlan(rooms, [{ id: "ghost", kind: "agent", roomId: "nowhere", department: null }]);

    expect(stray.flatMap(({ desks }) => desks)).toEqual([]);
  });
});
