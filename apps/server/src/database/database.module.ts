import { join } from "node:path";

import { Global, Module } from "@nestjs/common";

import { WORKSPACE_ROOT } from "../workspace/const";
import { findOfficeRoot } from "../workspace/utils/find-office-root";
import {
  DATABASE,
  DATABASE_FILE,
  DATABASE_FILE_NAME,
  LEGACY_DATA_DIRECTORY,
  LEGACY_DATA_DIRECTORY_NAME
} from "./const";
import { DatabaseCloserService } from "./database-closer.service";
import { openOfficeDatabase } from "./utils/open-office-database";

/**
 * The office's one SQLite database, `agent-office.db` at the root of the workspace it runs in, opened
 * and migrated at start and closed at shutdown. The data folder it replaces was in the office's root.
 */
@Global()
@Module({
  providers: [
    {
      provide: DATABASE_FILE,
      inject: [WORKSPACE_ROOT],
      useFactory: (workspaceRoot: string) => join(workspaceRoot, DATABASE_FILE_NAME)
    },
    {
      provide: LEGACY_DATA_DIRECTORY,
      useFactory: () => join(findOfficeRoot(import.meta.dirname), LEGACY_DATA_DIRECTORY_NAME)
    },
    { provide: DATABASE, inject: [DATABASE_FILE, LEGACY_DATA_DIRECTORY], useFactory: openOfficeDatabase },
    DatabaseCloserService
  ],
  exports: [DATABASE]
})
export class DatabaseModule {}
