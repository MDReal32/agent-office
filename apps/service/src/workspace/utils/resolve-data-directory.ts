import { resolve } from "node:path";

import { DEFAULT_DATA_DIRECTORY } from "../const";

/**
 * A relative `OFFICE_DATA_DIR` is read from the office's root, not from the folder a task runs in.
 */
export const resolveDataDirectory = (officeRoot: string, dataDirectory: string | undefined) =>
  resolve(officeRoot, dataDirectory ?? DEFAULT_DATA_DIRECTORY);
