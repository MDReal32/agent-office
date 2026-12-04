import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { TestingModuleBuilder } from "@nestjs/testing";

import { DATABASE_FILE, IN_MEMORY_DATABASE, LEGACY_DATA_DIRECTORY } from "../const";

/**
 * Gives a test's office a database in memory, and an empty folder where it would look for old data.
 */
export const overrideDatabase = (builder: TestingModuleBuilder) =>
  builder
    .overrideProvider(DATABASE_FILE)
    .useValue(IN_MEMORY_DATABASE)
    .overrideProvider(LEGACY_DATA_DIRECTORY)
    .useValue(join(mkdtempSync(join(tmpdir(), "office-legacy-data-")), "data"));
