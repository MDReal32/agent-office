import { Global, Module } from "@nestjs/common";

import { env } from "../env";
import { OFFICE_CONFIG, OFFICE_DATA_DIRECTORY, WORKSPACE_ROOT } from "./const";
import { findOfficeRoot } from "./utils/find-office-root";
import { loadOfficeConfig } from "./utils/load-office-config";
import { resolveDataDirectory } from "./utils/resolve-data-directory";
import { resolveWorkspaceRoot } from "./utils/resolve-workspace-root";

/**
 * The workspace the agents work in and how it describes itself, read once at start. The service
 * refuses to start when either is wrong, naming what is.
 */
@Global()
@Module({
  providers: [
    { provide: WORKSPACE_ROOT, useFactory: () => resolveWorkspaceRoot(env.OFFICE_WORKSPACE) },
    { provide: OFFICE_CONFIG, inject: [WORKSPACE_ROOT], useFactory: loadOfficeConfig },
    {
      provide: OFFICE_DATA_DIRECTORY,
      useFactory: () => resolveDataDirectory(findOfficeRoot(import.meta.dirname), env.OFFICE_DATA_DIR)
    }
  ],
  exports: [WORKSPACE_ROOT, OFFICE_CONFIG, OFFICE_DATA_DIRECTORY]
})
export class WorkspaceModule {}
