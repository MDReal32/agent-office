import { DatabaseSync } from "node:sqlite";

import { describe, expect, it } from "vitest";

import { IN_MEMORY_DATABASE, MIGRATIONS } from "../const";
import { migrateDatabase } from "./migrate-database";

describe("migrateDatabase", () => {
  it("brings a new database to the newest version, and runs nothing again after", () => {
    const database = new DatabaseSync(IN_MEMORY_DATABASE);

    expect(migrateDatabase(database)).toBe(0);
    expect(database.prepare("SELECT version FROM schema_version").get()).toEqual({ version: MIGRATIONS.length });
    expect(migrateDatabase(database)).toBe(MIGRATIONS.length);
  });
});
