import { existsSync } from "node:fs";
import { dirname, join } from "node:path";

import { WORKSPACE_MARKER } from "./const";
import { WorkspaceRootNotFoundError } from "./errors/workspace-root-not-found.error";

export const findWorkspaceRoot = (startDirectory: string) => {
  let directory = startDirectory;

  while (!existsSync(join(directory, WORKSPACE_MARKER))) {
    const parent = dirname(directory);
    if (parent === directory) {
      throw new WorkspaceRootNotFoundError(startDirectory);
    }

    directory = parent;
  }

  return directory;
};
