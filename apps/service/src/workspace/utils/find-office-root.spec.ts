import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { OfficeRootNotFoundError } from "../errors/office-root-not-found.error";
import { findOfficeRoot } from "./find-office-root";

describe("findOfficeRoot", () => {
  let sandbox: string;

  beforeEach(() => {
    sandbox = mkdtempSync(join(tmpdir(), "office-root-"));
  });

  afterEach(() => {
    rmSync(sandbox, { recursive: true, force: true });
  });

  it("walks up from an app folder to the folder holding nx.json", () => {
    writeFileSync(join(sandbox, "nx.json"), "{}");
    const appDirectory = join(sandbox, "apps", "service", "src");
    mkdirSync(appDirectory, { recursive: true });

    expect(findOfficeRoot(appDirectory)).toBe(sandbox);
  });

  it("returns the start folder when it is the root", () => {
    writeFileSync(join(sandbox, "nx.json"), "{}");

    expect(findOfficeRoot(sandbox)).toBe(sandbox);
  });

  it("throws when no folder above holds nx.json", () => {
    expect(() => findOfficeRoot(sandbox)).toThrow(OfficeRootNotFoundError);
  });
});
