import { existsSync } from "node:fs";
import { dirname, join } from "node:path";

import { OFFICE_ROOT_MARKER } from "../const";
import { OfficeRootNotFoundError } from "../errors/office-root-not-found.error";

export const findOfficeRoot = (startDirectory: string) => {
  let directory = startDirectory;

  while (!existsSync(join(directory, OFFICE_ROOT_MARKER))) {
    const parent = dirname(directory);
    if (parent === directory) {
      throw new OfficeRootNotFoundError(startDirectory);
    }

    directory = parent;
  }

  return directory;
};
