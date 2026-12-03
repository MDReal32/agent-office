import { Global, Module } from "@nestjs/common";

import { OFFICE_CONFIG, WORKSPACE_ROOT } from "./const";
import { findWorkspaceRoot } from "./utils/find-workspace-root";
import { loadOfficeConfig } from "./utils/load-office-config";

/**
 * The workspace the agents work in, which is the one the office is started inside, and how it
 * describes itself, read once at start. The service refuses to start when either is wrong, naming
 * what is.
 */
@Global()
@Module({
  providers: [
    { provide: WORKSPACE_ROOT, useFactory: () => findWorkspaceRoot(process.cwd()) },
    { provide: OFFICE_CONFIG, inject: [WORKSPACE_ROOT], useFactory: loadOfficeConfig }
  ],
  exports: [WORKSPACE_ROOT, OFFICE_CONFIG]
})
export class WorkspaceModule {}
