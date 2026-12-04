import { writeFileSync } from "node:fs";

import type { RosterAgent } from "@agent-office/api";

import { formatAgentFile } from "./format-agent-file";

export const writeAgentFile = (path: string, agent: RosterAgent, frontmatter: Record<string, unknown> = {}) => {
  writeFileSync(path, formatAgentFile(agent, frontmatter));
};
