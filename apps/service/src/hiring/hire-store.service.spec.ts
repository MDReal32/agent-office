import { describe, expect, it } from "vitest";

import { openTestDatabase } from "../database/testing/open-test-database";
import { HireStoreService } from "./hire-store.service";

const HIRE = {
  agent: {
    id: "researcher",
    description: "Reads papers.",
    department: "research",
    model: null,
    tools: ["Read"],
    person: null,
    instructions: "You read papers."
  },
  room: { id: "lab", departments: ["research"] },
  pullRequest: { number: 7, url: "https://github.com/example-org/workspace/pull/7" }
};

describe("HireStoreService", () => {
  it("keeps each hire until it is removed, one per agent", () => {
    const store = new HireStoreService(openTestDatabase());

    store.add(HIRE);
    store.add({ ...HIRE, room: null });
    expect(store.list()).toEqual([{ ...HIRE, room: null }]);

    store.remove("researcher");
    expect(store.list()).toEqual([]);
  });
});
