import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, it } from "node:test";

import { DEFAULT_OFFICE_URL } from "./const.js";
import { findOfficeUrl } from "./find-office-url.js";

const workspaceWithEnv = text => {
  const directory = mkdtempSync(join(tmpdir(), "office-hook-"));
  writeFileSync(join(directory, ".env"), text);
  return directory;
};

describe("findOfficeUrl", () => {
  it("takes the address the environment sets", () => {
    const workspace = workspaceWithEnv("AGENT_OFFICE_URL=http://localhost:4100\n");

    assert.equal(findOfficeUrl({ AGENT_OFFICE_URL: "http://localhost:4200" }, workspace), "http://localhost:4200");
  });

  it("reads the address from the workspace's .env, as the office does", () => {
    const workspace = workspaceWithEnv("SECRET=x\nAGENT_OFFICE_URL=http://localhost:4100\n");

    assert.equal(findOfficeUrl({}, workspace), "http://localhost:4100");
  });

  it("falls back to the office's default without an address", () => {
    assert.equal(findOfficeUrl({}, workspaceWithEnv("SECRET=x\n")), DEFAULT_OFFICE_URL);
    assert.equal(findOfficeUrl({}, mkdtempSync(join(tmpdir(), "office-hook-"))), DEFAULT_OFFICE_URL);
    assert.equal(findOfficeUrl({}, undefined), DEFAULT_OFFICE_URL);
  });
});
