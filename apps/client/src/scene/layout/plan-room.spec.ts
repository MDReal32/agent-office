import { describe, expect, it } from "vitest";

import { planRoom } from "./plan-room";

const department = { id: "programming", kind: "department" } as const;

describe("planRoom", () => {
  it("spreads people evenly over as few pods as hold them", () => {
    const { seats, width } = planRoom(department, 6);
    const left = seats.filter(({ x }) => x < 0);

    expect(seats).toHaveLength(6);
    expect(left).toHaveLength(3);
    expect(width).toBeGreaterThan(planRoom(department, 4).width);
  });

  it("keeps every seat inside the room with its chair clear of the walls", () => {
    const { seats, width, depth } = planRoom(department, 9);

    expect(seats.every(({ x, z }) => Math.abs(x) < width / 2 - 1 && Math.abs(z) < depth / 2 - 1)).toBe(true);
  });

  it("keeps floor for a lounge in the founders' room only", () => {
    expect(planRoom({ id: "founders", kind: "founders" }, 1).lounge).not.toBeNull();
    expect(planRoom(department, 1).lounge).toBeNull();
  });
});
