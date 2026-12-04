import { existsSync, readFileSync } from "node:fs";

import type { z } from "zod";

/**
 * A JSON file read into what `schema` describes, null when there is no such file. A file that isn't
 * what `schema` describes is refused.
 */
export const readJsonFile = <Schema extends z.ZodType>(path: string, schema: Schema) => {
  if (!existsSync(path)) {
    return null;
  }

  return schema.parse(JSON.parse(readFileSync(path, "utf8")));
};
