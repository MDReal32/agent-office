import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { SUPERADMIN_FILE } from "./const";
import { SuperadminService } from "./superadmin.service";

describe("SuperadminService", () => {
  let dataDirectory: string;

  beforeEach(() => {
    dataDirectory = mkdtempSync(join(tmpdir(), "office-data-"));
  });

  afterEach(() => {
    rmSync(dataDirectory, { recursive: true, force: true });
  });

  it("makes the first person to sign in the superadmin, and keeps them", () => {
    const superadmin = new SuperadminService(dataDirectory);

    expect(superadmin.claim("octocat")).toBe(true);
    expect(superadmin.claim("hubot")).toBe(false);
    expect(superadmin.claim("Octocat")).toBe(true);
    expect(JSON.parse(readFileSync(join(dataDirectory, SUPERADMIN_FILE), "utf8"))).toEqual({ login: "octocat" });
  });

  it("keeps the superadmin across a restart", () => {
    new SuperadminService(dataDirectory).claim("octocat");

    expect(new SuperadminService(dataDirectory).claim("hubot")).toBe(false);
  });

  it("creates the data folder when it is missing", () => {
    const superadmin = new SuperadminService(join(dataDirectory, "not-yet"));

    expect(superadmin.claim("octocat")).toBe(true);
  });
});
