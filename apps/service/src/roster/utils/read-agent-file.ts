import { readFileSync } from "node:fs";
import { basename } from "node:path";

import { AGENT_FILE_EXTENSION } from "../../floor-plan/const";
import { AgentFileInvalidError } from "../../floor-plan/errors/agent-file-invalid.error";
import { splitFrontmatter } from "../../floor-plan/utils/split-frontmatter";
import { agentFileFrontmatterSchema } from "../schema/agent-file-frontmatter.schema";
import type { AgentFile } from "../types/agent-file";
import { isRecord } from "./is-record";
import { parseTools } from "./parse-tools";

export const readAgentFile = (path: string) => {
  const { frontmatter, body } = splitFrontmatter(readFileSync(path, "utf8"));
  const raw = isRecord(frontmatter) ? frontmatter : {};
  const parsed = agentFileFrontmatterSchema.safeParse(raw);
  if (!parsed.success) {
    throw new AgentFileInvalidError(path, parsed.error.message);
  }

  const { name, description, department, model, tools, person } = parsed.data;
  return {
    path,
    frontmatter: raw,
    agent: {
      id: name ?? basename(path, AGENT_FILE_EXTENSION),
      description: description ?? "",
      department: department ?? null,
      model: model ?? null,
      tools: parseTools(tools),
      person: person ?? null,
      instructions: body.replace(/^\s+/, "")
    }
  } satisfies AgentFile;
};
