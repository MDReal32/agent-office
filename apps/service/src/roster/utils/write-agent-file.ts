import { writeFileSync } from "node:fs";

import type { RosterAgent } from "@agent-office/api";
import { stringify } from "yaml";

import { TOOLS_SEPARATOR } from "../const";

/**
 * Writes the agent's file with the frontmatter it had, its edited settings set or, when empty,
 * removed, and its instructions as the text below.
 */
export const writeAgentFile = (path: string, agent: RosterAgent, frontmatter: Record<string, unknown> = {}) => {
  const edited: Record<string, unknown> = {
    ...frontmatter,
    name: agent.id,
    description: agent.description,
    department: agent.department ?? undefined,
    model: agent.model ?? undefined,
    tools: agent.tools.length > 0 ? agent.tools.join(TOOLS_SEPARATOR) : undefined,
    person: agent.person ?? undefined
  };
  const kept = Object.fromEntries(Object.entries(edited).filter(([, value]) => value !== undefined));

  writeFileSync(path, `---\n${stringify(kept)}---\n\n${agent.instructions.trim()}\n`);
};
