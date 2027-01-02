import { describe, expect, it } from "vitest";

import { BUILT_IN_VISITORS, VISITOR_PARTS } from "./const";
import { visitorFigure } from "./visitor-figure";

const PLUGIN_AGENTS = Array.from({ length: 40 }, (_, index) => `plugin-agent-${index}`);

describe("visitorFigure", () => {
  it("gives each of Claude Code's own agents a figure no other of them shares", () => {
    const figures = [...BUILT_IN_VISITORS.keys()].map(name => JSON.stringify(visitorFigure(name)));

    expect(new Set(figures).size).toBe(figures.length);
  });

  it("puts any other agent together from the visitor parts, the same way on every visit", () => {
    const { gender, look } = visitorFigure("superpowers:code-reviewer");

    expect(visitorFigure("superpowers:code-reviewer")).toEqual({ gender, look });
    expect(VISITOR_PARTS.genders).toContain(gender);
    expect(VISITOR_PARTS.skins).toContain(look.skin);
    expect(VISITOR_PARTS.hair[gender]).toContain(look.hair);
    expect(VISITOR_PARTS.hairColors).toContain(look.hairColor);
    expect(VISITOR_PARTS.tops).toContain(look.top);
    expect(VISITOR_PARTS.bottoms).toContain(look.bottom);
  });

  it("draws agents whose names differ only at the end as different people", () => {
    const figures = PLUGIN_AGENTS.map(name => JSON.stringify(visitorFigure(name)));
    const tops = PLUGIN_AGENTS.map(name => visitorFigure(name).look.top);

    expect(new Set(figures).size).toBe(PLUGIN_AGENTS.length);
    expect(new Set(tops).size).toBe(VISITOR_PARTS.tops.length);
  });

  it.each(["constructor", "__proto__", "toString"])("draws an agent called %s like any other", name => {
    expect(VISITOR_PARTS.skins).toContain(visitorFigure(name).look.skin);
  });

  it("gives only men a beard", () => {
    const women = PLUGIN_AGENTS.map(visitorFigure).filter(({ gender }) => gender === "female");

    expect(women.length).toBeGreaterThan(0);
    expect(women.every(({ look }) => !look.beard)).toBe(true);
  });
});
