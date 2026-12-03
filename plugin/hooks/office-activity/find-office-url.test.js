import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { describe, it } from "node:test";

import { DATABASE_FILE_NAME, DEFAULT_OFFICE_URL, OFFICE_CONFIG_FILE } from "./const.js";
import { findOfficeUrl } from "./find-office-url.js";

const createWorkspace = savedUrl => {
  const directory = mkdtempSync(join(tmpdir(), "office-hook-"));
  mkdirSync(join(directory, ".claude/office"), { recursive: true });
  writeFileSync(join(directory, OFFICE_CONFIG_FILE), "coordinator:\n  agent: coordinator\n");
  writeFileSync(join(directory, ".env"), "AGENT_OFFICE_URL=http://localhost:4900\n");
  if (savedUrl) {
    const database = new DatabaseSync(join(directory, DATABASE_FILE_NAME));
    database.exec("CREATE TABLE settings (name TEXT PRIMARY KEY, value TEXT NOT NULL)");
    database.prepare("INSERT INTO settings (name, value) VALUES ('office_url', ?)").run(savedUrl);
    database.close();
  }
  return directory;
};

describe("findOfficeUrl", () => {
  it("takes the address the environment sets", () => {
    const workspace = createWorkspace("http://localhost:4100");

    assert.equal(findOfficeUrl({ AGENT_OFFICE_URL: "http://localhost:4200" }, workspace), "http://localhost:4200");
  });

  it("reads the address setup saved, from a folder inside the workspace too", () => {
    const workspace = createWorkspace("http://localhost:4100");
    const inside = join(workspace, "apps", "web");
    mkdirSync(inside, { recursive: true });

    assert.equal(findOfficeUrl({}, workspace), "http://localhost:4100");
    assert.equal(findOfficeUrl({}, inside), "http://localhost:4100");
  });

  it("never reads the workspace's .env, and falls back to the office's default", () => {
    assert.equal(findOfficeUrl({}, createWorkspace(null)), DEFAULT_OFFICE_URL);
    assert.equal(findOfficeUrl({}, mkdtempSync(join(tmpdir(), "office-hook-"))), DEFAULT_OFFICE_URL);
    assert.equal(findOfficeUrl({}, undefined), DEFAULT_OFFICE_URL);
  });
});
