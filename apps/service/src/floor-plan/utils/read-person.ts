import { existsSync, readFileSync } from "node:fs";

import { PersonFileInvalidError } from "../errors/person-file-invalid.error";
import { personFrontmatterSchema } from "../schema/person-frontmatter.schema";
import { readFrontmatter } from "./read-frontmatter";

/**
 * The person a markdown file's frontmatter names under `person`, or null when the file or the block is
 * missing, such as for Claude Code's own agents. A block that is there but malformed fails loudly.
 */
export const readPerson = (path: string) => {
  if (!existsSync(path)) {
    return null;
  }

  const parsed = personFrontmatterSchema.safeParse(readFrontmatter(readFileSync(path, "utf8")) ?? {});
  if (!parsed.success) {
    throw new PersonFileInvalidError(path, parsed.error.message);
  }

  return parsed.data.person ?? null;
};
