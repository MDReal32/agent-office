import { describe, expect, it } from "vitest";

import { openTestDatabase } from "../database/testing/open-test-database";
import { SuperadminService } from "./superadmin.service";

describe("SuperadminService", () => {
  it("makes the first person to sign in the superadmin, and keeps them", () => {
    const superadmin = new SuperadminService(openTestDatabase());

    expect(superadmin.find()).toBeNull();
    expect(superadmin.claim("octocat")).toBe(true);
    expect(superadmin.claim("hubot")).toBe(false);
    expect(superadmin.claim("Octocat")).toBe(true);
    expect(superadmin.find()).toBe("octocat");
  });

  it("keeps the superadmin across a restart", () => {
    const database = openTestDatabase();
    new SuperadminService(database).claim("octocat");

    expect(new SuperadminService(database).claim("hubot")).toBe(false);
  });
});
