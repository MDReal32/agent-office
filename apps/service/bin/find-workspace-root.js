import { existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const OFFICE_CONFIG_FILE = join(".claude", "office", "office.yml");

/**
 * The nearest folder at or above `startDirectory` holding `.claude/office/office.yml`, or null. The
 * service finds its workspace the same way; the launcher needs it first, to load the workspace's
 * `.env` before the service reads its settings.
 */
export const findWorkspaceRoot = startDirectory => {
  let directory = resolve(startDirectory);
  while (!existsSync(join(directory, OFFICE_CONFIG_FILE))) {
    const parent = dirname(directory);
    if (parent === directory) {
      return null;
    }
    directory = parent;
  }

  return directory;
};
