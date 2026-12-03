import type { RosterAgent } from "@agent-office/api";

/**
 * An agent with the file it is defined in, and that file's frontmatter as it is, so a change keeps
 * the settings the page doesn't edit.
 */
export interface AgentFile {
  path: string;
  agent: RosterAgent;
  frontmatter: Record<string, unknown>;
}
