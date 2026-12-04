import { existsSync } from "node:fs";
import { join } from "node:path";

import { DATABASE_FILE_NAME } from "../../database/const";
import { openDatabase } from "../../database/utils/open-database";
import { readSavedSettings } from "../../settings/utils/read-saved-settings";

/**
 * The settings saved in the workspace's database, or none when setup never created it. It never
 * creates the database itself.
 */
export const readWorkspaceSettings = (workspaceRoot: string) => {
  const databaseFile = join(workspaceRoot, DATABASE_FILE_NAME);
  if (!existsSync(databaseFile)) {
    return {};
  }

  const { database } = openDatabase(databaseFile);
  try {
    return readSavedSettings(database);
  } finally {
    database.close();
  }
};
