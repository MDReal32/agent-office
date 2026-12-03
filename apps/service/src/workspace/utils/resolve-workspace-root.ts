import { statSync } from "node:fs";
import { resolve } from "node:path";

import { WorkspaceNotFoundError } from "../errors/workspace-not-found.error";

export const resolveWorkspaceRoot = (workspacePath: string) => {
  const workspaceRoot = resolve(workspacePath);
  if (!statSync(workspaceRoot, { throwIfNoEntry: false })?.isDirectory()) {
    throw new WorkspaceNotFoundError(workspaceRoot);
  }

  return workspaceRoot;
};
