import { existsSync, readdirSync } from "node:fs";

export const listDirectories = (path: string) => {
  if (!existsSync(path)) {
    return [];
  }

  return readdirSync(path, { withFileTypes: true })
    .filter(entry => entry.isDirectory())
    .map(entry => entry.name);
};
