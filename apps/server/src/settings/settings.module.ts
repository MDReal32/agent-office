import type { DatabaseSync } from "node:sqlite";

import { Global, Module } from "@nestjs/common";

import { DATABASE } from "../database/const";
import { OFFICE_SETTINGS } from "./const";
import { readSavedSettings } from "./utils/read-saved-settings";
import { resolveOfficeSettings } from "./utils/resolve-office-settings";

/**
 * The settings `agent-office setup` saved in the database, read once at start, with any
 * `AGENT_OFFICE_` environment variable overriding its setting.
 */
@Global()
@Module({
  providers: [
    {
      provide: OFFICE_SETTINGS,
      inject: [DATABASE],
      useFactory: (database: DatabaseSync) => resolveOfficeSettings(readSavedSettings(database), process.env)
    }
  ],
  exports: [OFFICE_SETTINGS]
})
export class SettingsModule {}
