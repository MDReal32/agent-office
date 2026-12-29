import { describe, expect, it } from "vitest";

import { chooseSwipedDock } from "./choose-swiped-dock";
import { DOCK_ORDER } from "./const";

describe("chooseSwipedDock", () => {
  it.each([
    ["a long drag to the left", -150, 0, "work"],
    ["a long drag to the right", 150, 0, "roster"],
    ["a short drag", -60, 0, "brief"],
    ["a short flick", -40, -0.9, "work"],
    ["a long drag flicked back", -150, 0.9, "brief"]
  ] as const)("answers %s from the middle panel", (_name, moved, speed, dock) => {
    expect(chooseSwipedDock(DOCK_ORDER, "brief", { moved, speed, width: 358 })).toBe(dock);
  });

  it("stays on the outer panels when there is nothing further", () => {
    expect(chooseSwipedDock(DOCK_ORDER, "roster", { moved: 300, speed: 2, width: 358 })).toBe("roster");
    expect(chooseSwipedDock(["roster", "brief"], "brief", { moved: -300, speed: -2, width: 358 })).toBe("brief");
  });
});
