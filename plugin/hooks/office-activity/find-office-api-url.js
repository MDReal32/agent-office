import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { parseEnv } from "node:util";

import { DEFAULT_OFFICE_API_URL, OFFICE_API_URL_VARIABLE, WORKSPACE_ENV_FILE } from "./const.js";

/**
 * Where the office listens, found the way the office finds it: the environment first, then the
 * workspace's `.env`, then the office's default. `projectDirectory` is the workspace, from Claude
 * Code's `CLAUDE_PROJECT_DIR`.
 */
export const findOfficeApiUrl = (environment, projectDirectory) => {
  if (environment[OFFICE_API_URL_VARIABLE]) {
    return environment[OFFICE_API_URL_VARIABLE];
  }

  const envFile = projectDirectory ? join(projectDirectory, WORKSPACE_ENV_FILE) : null;
  if (!envFile || !existsSync(envFile)) {
    return DEFAULT_OFFICE_API_URL;
  }

  return parseEnv(readFileSync(envFile, "utf8"))[OFFICE_API_URL_VARIABLE] || DEFAULT_OFFICE_API_URL;
};
