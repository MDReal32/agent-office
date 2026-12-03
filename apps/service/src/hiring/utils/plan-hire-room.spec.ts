import { describe, expect, it } from "vitest";

import { DepartmentTakenException } from "../../roster/exceptions/department-taken.exception";
import { planHireRoom } from "./plan-hire-room";

const ROOMS = [{ id: "engineering", departments: ["frontend"] }];

describe("planHireRoom", () => {
  it("adds a new department to the room it names, or a new room with it", () => {
    expect(planHireRoom(ROOMS, "engineering", "qa")).toEqual({ id: "engineering", departments: ["frontend", "qa"] });
    expect(planHireRoom(ROOMS, "testing", "qa")).toEqual({ id: "testing", departments: ["qa"] });
  });

  it("changes no room for a department that sits in it already, or an agent without one", () => {
    expect(planHireRoom(ROOMS, "engineering", "frontend")).toBeNull();
    expect(planHireRoom(ROOMS, null, null)).toBeNull();
  });

  it("refuses a department another room holds", () => {
    expect(() => planHireRoom(ROOMS, "testing", "frontend")).toThrow(DepartmentTakenException);
  });
});
