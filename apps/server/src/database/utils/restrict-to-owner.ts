import { chmodSync, existsSync } from "node:fs";

const OWNER_ONLY = 0o600;

/**
 * Lets only the user who runs the office read and write the database's files.
 */
export const restrictToOwner = (files: string[]) => {
  for (const file of files.filter(path => existsSync(path))) {
    chmodSync(file, OWNER_ONLY);
  }
};
