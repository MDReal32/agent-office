import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, it } from "node:test";

import { DEFAULT_OFFICE_API_URL } from "./const.js";
import { findOfficeApiUrl } from "./find-office-api-url.js";

const workspaceWithEnv = text => {
  const directory = mkdtempSync(join(tmpdir(), "office-hook-"));
  writeFileSync(join(directory, ".env"), text);
  return directory;
};

describe("findOfficeApiUrl", () => {
  it("takes the address the environment sets", () => {
    const workspace = workspaceWithEnv("OFFICE_API_URL=http://localhost:4100\n");

    assert.equal(findOfficeApiUrl({ OFFICE_API_URL: "http://localhost:4200" }, workspace), "http://localhost:4200");
  });

  it("reads the address from the workspace's .env, as the office does", () => {
    const workspace = workspaceWithEnv("SECRET=x\nOFFICE_API_URL=http://localhost:4100\n");

    assert.equal(findOfficeApiUrl({}, workspace), "http://localhost:4100");
  });

  it("falls back to the office's default without an address", () => {
    assert.equal(findOfficeApiUrl({}, workspaceWithEnv("SECRET=x\n")), DEFAULT_OFFICE_API_URL);
    assert.equal(findOfficeApiUrl({}, mkdtempSync(join(tmpdir(), "office-hook-"))), DEFAULT_OFFICE_API_URL);
    assert.equal(findOfficeApiUrl({}, undefined), DEFAULT_OFFICE_API_URL);
  });
});
