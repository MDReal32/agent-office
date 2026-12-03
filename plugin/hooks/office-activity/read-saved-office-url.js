import { existsSync } from "node:fs";
import { join } from "node:path";

import { DATABASE_FILE_NAME, OFFICE_URL_SETTING } from "./const.js";

/**
 * The address `agent-office setup` saved in the workspace's database, or null without one. A Node
 * without `node:sqlite` can't read it, and the hook then uses the office's default.
 */
export const readSavedOfficeUrl = workspaceRoot => {
  const databaseFile = join(workspaceRoot, DATABASE_FILE_NAME);
  const sqlite = process.getBuiltinModule?.("node:sqlite");
  if (!sqlite || !existsSync(databaseFile)) {
    return null;
  }

  const database = new sqlite.DatabaseSync(databaseFile, { readOnly: true });
  try {
    const row = database.prepare("SELECT value FROM settings WHERE name = ?").get(OFFICE_URL_SETTING);
    return row?.value ?? null;
  } finally {
    database.close();
  }
};
