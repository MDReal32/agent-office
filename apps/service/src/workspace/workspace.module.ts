import { Global, Module } from "@nestjs/common";

import { env } from "../env";
import { OFFICE_CONFIG, OFFICE_DATA_DIRECTORY, WORKSPACE_ROOT } from "./const";
import { findOfficeRoot } from "./utils/find-office-root";
import { findWorkspaceRoot } from "./utils/find-workspace-root";
import { loadOfficeConfig } from "./utils/load-office-config";
import { resolveDataDirectory } from "./utils/resolve-data-directory";

/**
 * The workspace the agents work in, which is the one the office is started inside, and how it
 * describes itself, read once at start. The service refuses to start when either is wrong, naming
 * what is.
 */
@Global()
@Module({
  providers: [
    { provide: WORKSPACE_ROOT, useFactory: () => findWorkspaceRoot(process.cwd()) },
    { provide: OFFICE_CONFIG, inject: [WORKSPACE_ROOT], useFactory: loadOfficeConfig },
    {
      provide: OFFICE_DATA_DIRECTORY,
      useFactory: () => resolveDataDirectory(findOfficeRoot(import.meta.dirname), env.OFFICE_DATA_DIR)
    }
  ],
  exports: [WORKSPACE_ROOT, OFFICE_CONFIG, OFFICE_DATA_DIRECTORY]
})
export class WorkspaceModule {}
