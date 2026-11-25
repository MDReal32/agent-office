import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../../testing/captured-floor-plan";
import { DOOR_WIDTH, FACILITY_MIN_WIDTH, HALL_WIDTH } from "../const";
import type { SpaceFootprint } from "../types/space-footprint";
import { layoutFloorPlan } from "./layout-floor-plan";

const { rooms, occupants } = CAPTURED_FLOOR_PLAN;

describe("layoutFloorPlan", () => {
  const floor = layoutFloorPlan(rooms, occupants);
  const spaces: SpaceFootprint[] = [...floor.rooms, ...floor.facilities];
  const backRow = spaces.filter(({ rotation }) => rotation === 0);
  const frontRow = spaces.filter(({ rotation }) => rotation !== 0);
  const hallBack = -floor.depth / 2 + Math.max(...backRow.map(({ depth }) => depth));

  it("lays out every room once, in the floor plan's order", () => {
    expect(floor.rooms.map(({ room }) => room.id)).toEqual(rooms.map(({ id }) => id));
  });

  it("adds a meeting room, a kitchen, restrooms and a reception", () => {
    expect(floor.facilities.map(({ kind }) => kind).sort()).toEqual(["kitchen", "meeting", "reception", "restrooms"]);
  });

  it("gives every occupant a desk inside their own room", () => {
    const desks = floor.rooms.flatMap(layout =>
      layout.desks.map(desk => ({
        ...desk,
        inside: Math.abs(desk.x - layout.x) < layout.width / 2 && Math.abs(desk.z - layout.z) < layout.depth / 2
      }))
    );

    expect(desks.map(({ occupantId }) => occupantId).sort()).toEqual(occupants.map(({ id }) => id).sort());
    expect(desks.every(({ inside }) => inside)).toBe(true);
  });

  it("runs both rows from the hall to the outer walls", () => {
    const backEdges = backRow.flatMap(({ z, depth }) => [z - depth / 2 + floor.depth / 2, z + depth / 2 - hallBack]);
    const frontEdges = frontRow.flatMap(({ z, depth }) => [
      z - depth / 2 - hallBack - HALL_WIDTH,
      z + depth / 2 - floor.depth / 2
    ]);

    expect([...backEdges, ...frontEdges].every(offset => Math.abs(offset) < 1e-9)).toBe(true);
  });

  it("fills each row wall to wall, with no gap between neighbours", () => {
    const gaps = [backRow, frontRow].flatMap(row => {
      const edges = [...row]
        .sort((first, second) => first.x - second.x)
        .flatMap(({ x, width }) => [x - width / 2, x + width / 2]);
      const inner = edges.slice(1, -1);
      return [
        (edges[0] ?? Number.NaN) + floor.width / 2,
        (edges.at(-1) ?? Number.NaN) - floor.width / 2,
        ...inner
          .filter((_, index) => index % 2 === 0)
          .map((right, index) => right - (inner[2 * index + 1] ?? Number.NaN))
      ];
    });

    expect(gaps.every(gap => Math.abs(gap) < 1e-9)).toBe(true);
  });

  it("lets rooms differ in size with the people in them", () => {
    expect(new Set(floor.rooms.map(({ width }) => width.toFixed(2))).size).toBeGreaterThan(1);
  });

  it("opens the entrance into the middle of the reception, in the front row", () => {
    const reception = floor.facilities.find(({ kind }) => kind === "reception");

    expect(reception?.rotation).toBe(Math.PI);
    expect(reception?.x).toBe(floor.entranceX);
    expect(reception?.width).toBeGreaterThanOrEqual(FACILITY_MIN_WIDTH.reception - 1e-9);
    expect(reception?.opening.kind).toBe("open");
  });

  it("keeps the entrance near the middle of the front", () => {
    expect(Math.abs(floor.entranceX)).toBeLessThan(floor.width / 4);
  });

  it("puts every door in its hall wall, on the side nearest the middle of the floor", () => {
    const doors = spaces.flatMap(space => (space.opening.kind === "door" ? [{ ...space, door: space.opening }] : []));
    const doorWorldX = doors.map(({ x, rotation, door }) => x + (rotation === 0 ? door.x : -door.x));

    expect(doors.every(({ width, door }) => Math.abs(door.x) + DOOR_WIDTH / 2 < width / 2)).toBe(true);
    expect(doors.every(({ x }, index) => Math.abs(doorWorldX[index] ?? Number.NaN) <= Math.abs(x) + 1e-9)).toBe(true);
  });

  it("never lets two spaces overlap", () => {
    const overlapping = spaces.flatMap((first, index) =>
      spaces
        .slice(index + 1)
        .filter(
          second =>
            (first.width + second.width) / 2 - Math.abs(first.x - second.x) > 1e-9 &&
            (first.depth + second.depth) / 2 - Math.abs(first.z - second.z) > 1e-9
        )
    );

    expect(overlapping).toEqual([]);
  });

  it("never stacks two desks on one spot", () => {
    const desks = floor.rooms.flatMap(({ desks: placed }) => placed);
    const crowded = desks.flatMap((first, index) =>
      desks.slice(index + 1).filter(second => Math.hypot(first.x - second.x, first.z - second.z) < 1.5)
    );

    expect(crowded).toEqual([]);
  });

  it("runs the hall's centre line between the two rows", () => {
    expect(floor.hallZ).toBeCloseTo(hallBack + HALL_WIDTH / 2);
  });

  it("gives an occupant of an unlisted room no desk", () => {
    const stray = layoutFloorPlan(rooms, [
      { id: "ghost", kind: "agent", roomId: "nowhere", department: null, person: null }
    ]);

    expect(stray.rooms.flatMap(({ desks }) => desks)).toEqual([]);
  });
});
