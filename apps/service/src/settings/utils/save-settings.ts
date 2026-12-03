import type { DatabaseSync } from "node:sqlite";

import { runInTransaction } from "../../database/utils/run-in-transaction";
import { SETTING_KEYS, SETTING_NAMES } from "../const";
import type { SavedSettings } from "../types/saved-settings";

/**
 * Replaces every saved setting with `settings`: a setting it leaves out is removed.
 */
export const saveSettings = (database: DatabaseSync, settings: SavedSettings) => {
  const upsert = database.prepare(
    "INSERT INTO settings (name, value) VALUES (?, ?) ON CONFLICT (name) DO UPDATE SET value = excluded.value"
  );
  const remove = database.prepare("DELETE FROM settings WHERE name = ?");

  runInTransaction(database, () => {
    for (const key of SETTING_KEYS) {
      const value = settings[key];
      if (value === undefined) {
        remove.run(SETTING_NAMES[key]);
        continue;
      }

      upsert.run(SETTING_NAMES[key], value);
    }
  });
};
