import { describe, expect, it } from "vitest";

import { NEW_AGENT } from "./const";
import { hasDraftChanged } from "./has-draft-changed";

const EMPTY = { roomId: null, agent: NEW_AGENT };

const SAVED = { roomId: "lab", agent: { ...NEW_AGENT, id: "tester", department: "qa" } };

describe("hasDraftChanged", () => {
  it("counts nothing before the form changes", () => {
    expect(hasDraftChanged(EMPTY, EMPTY, null)).toBe(false);
    expect(hasDraftChanged(SAVED, SAVED, SAVED.agent)).toBe(false);
  });

  it("counts a changed field, a picked room and an agent Claude filled in", () => {
    const renamed = { ...SAVED, agent: { ...SAVED.agent, description: "Tests" } };
    expect(hasDraftChanged(renamed, SAVED, SAVED.agent)).toBe(true);
    expect(hasDraftChanged({ ...SAVED, roomId: "studio" }, SAVED, SAVED.agent)).toBe(true);
    expect(hasDraftChanged(SAVED, SAVED, null)).toBe(true);
    expect(hasDraftChanged(renamed, renamed, SAVED.agent)).toBe(true);
  });
});
