import { isAbsolute, join, relative, resolve, sep } from "node:path";

import { HR_WRITABLE_DIRECTORIES } from "../const";

/**
 * Whether a file lies inside one of the folders HR owns. The path resolves against the workspace
 * root first, so `..` can't lead out of them, and each folder goes through `join` so it uses the
 * platform's separator, as `relative` does: `\` on Windows.
 */
export const isHrFileAllowed = (workspaceRoot: string, filePath: string) => {
  const fromRoot = relative(workspaceRoot, resolve(workspaceRoot, filePath));
  if (fromRoot === "" || isAbsolute(fromRoot) || fromRoot === ".." || fromRoot.startsWith(`..${sep}`)) {
    return false;
  }

  return HR_WRITABLE_DIRECTORIES.some(directory => fromRoot.startsWith(`${join(directory)}${sep}`));
};
