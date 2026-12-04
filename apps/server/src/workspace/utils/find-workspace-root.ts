import { existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

import { OFFICE_CONFIG_FILE } from "../const";
import { WorkspaceNotFoundError } from "../errors/workspace-not-found.error";

/**
 * The office runs inside its workspace: the nearest folder at or above `startDirectory` that holds
 * `.claude/office/office.yml`, the way git finds a repository from any folder inside it.
 */
export const findWorkspaceRoot = (startDirectory: string) => {
  let directory = resolve(startDirectory);

  while (!existsSync(join(directory, OFFICE_CONFIG_FILE))) {
    const parent = dirname(directory);
    if (parent === directory) {
      throw new WorkspaceNotFoundError(startDirectory);
    }

    directory = parent;
  }

  return directory;
};
