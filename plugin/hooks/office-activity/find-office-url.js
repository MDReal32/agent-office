import { DEFAULT_OFFICE_URL, OFFICE_URL_VARIABLE } from "./const.js";
import { findWorkspaceRoot } from "./find-workspace-root.js";
import { readSavedOfficeUrl } from "./read-saved-office-url.js";

/**
 * Where the office listens, found the way the office finds it: the environment first, then the
 * address setup saved in the workspace's database, then the office's default. `projectDirectory` is
 * where the session runs, from Claude Code's `CLAUDE_PROJECT_DIR`.
 */
export const findOfficeUrl = (environment, projectDirectory) => {
  if (environment[OFFICE_URL_VARIABLE]) {
    return environment[OFFICE_URL_VARIABLE];
  }

  const workspaceRoot = projectDirectory ? findWorkspaceRoot(projectDirectory) : null;
  const savedUrl = workspaceRoot ? readSavedOfficeUrl(workspaceRoot) : null;

  return savedUrl ?? DEFAULT_OFFICE_URL;
};
