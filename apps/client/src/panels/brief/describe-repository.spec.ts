import { describe, expect, it } from "vitest";

import { describeRepository } from "./describe-repository";

describe("describeRepository", () => {
  it("says how a repository's brief stands", () => {
    const shop = { name: "shop", written: true, study: { status: "idle" } } as const;

    expect(describeRepository(shop)).toBe("shop");
    expect(describeRepository({ ...shop, written: false })).toBe("shop (no brief yet)");
    expect(describeRepository({ ...shop, study: { status: "waiting" } })).toBe("shop (waits for its study)");
    expect(describeRepository({ ...shop, study: { status: "running", step: "reading" } })).toBe("shop (being studied)");
    expect(describeRepository({ ...shop, study: { status: "failed", reason: "No." } })).toBe("shop (the study failed)");
  });
});
