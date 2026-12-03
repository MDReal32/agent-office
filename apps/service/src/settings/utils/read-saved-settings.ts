import type { DatabaseSync } from "node:sqlite";

import { SETTING_KEYS, SETTING_NAMES } from "../const";
import { settingRowSchema } from "../schema/setting-row.schema";
import type { SavedSettings } from "../types/saved-settings";

export const readSavedSettings = (database: DatabaseSync): SavedSettings => {
  const values = new Map(
    database
      .prepare("SELECT name, value FROM settings")
      .all()
      .map(row => settingRowSchema.parse(row))
      .map(({ name, value }) => [name, value])
  );

  return Object.fromEntries(
    SETTING_KEYS.filter(key => values.has(SETTING_NAMES[key])).map(key => [key, values.get(SETTING_NAMES[key])])
  );
};
