import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { OFFICE_ROOT_MARKER } from "../const";
import { OfficeRootNotFoundError } from "../errors/office-root-not-found.error";
import { findOfficeRoot } from "./find-office-root";

const markOfficeRoot = (directory: string) => {
  mkdirSync(join(directory, ".claude-plugin"));
  writeFileSync(join(directory, OFFICE_ROOT_MARKER), "{}");
};

describe("findOfficeRoot", () => {
  let sandbox: string;

  beforeEach(() => {
    sandbox = mkdtempSync(join(tmpdir(), "office-root-"));
  });

  afterEach(() => {
    rmSync(sandbox, { recursive: true, force: true });
  });

  it("walks up from an app folder to the folder holding the plugin marketplace", () => {
    markOfficeRoot(sandbox);
    const appDirectory = join(sandbox, "apps", "server", "src");
    mkdirSync(appDirectory, { recursive: true });

    expect(findOfficeRoot(appDirectory)).toBe(sandbox);
  });

  it("returns the start folder when it is the root", () => {
    markOfficeRoot(sandbox);

    expect(findOfficeRoot(sandbox)).toBe(sandbox);
  });

  it("throws when no folder above holds the plugin marketplace", () => {
    expect(() => findOfficeRoot(sandbox)).toThrow(OfficeRootNotFoundError);
  });
});
