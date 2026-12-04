import { readFileSync } from "node:fs";
import { basename } from "node:path";

import { AGENT_FILE_EXTENSION } from "../const";
import { AgentFileInvalidError } from "../errors/agent-file-invalid.error";
import { agentFrontmatterSchema } from "../schema/agent-frontmatter.schema";
import type { WorkspaceAgent } from "../types/workspace-agent";
import { readFrontmatter } from "./read-frontmatter";

/**
 * An agent is known by the `name` its file gives Claude Code, and by the file's name when it gives none.
 */
export const readWorkspaceAgent = (path: string) => {
  const parsed = agentFrontmatterSchema.safeParse(readFrontmatter(readFileSync(path, "utf8")) ?? {});
  if (!parsed.success) {
    throw new AgentFileInvalidError(path, parsed.error.message);
  }

  const { name, department, person } = parsed.data;
  return {
    id: name ?? basename(path, AGENT_FILE_EXTENSION),
    department: department ?? null,
    person: person ?? null
  } satisfies WorkspaceAgent;
};
