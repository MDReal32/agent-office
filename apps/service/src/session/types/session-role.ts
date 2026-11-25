/**
 * What a session's main thread is: an agent from the workspace's agent files, or Claude Code's own
 * with a model, and what the office adds to its system prompt.
 */
export interface SessionRole {
  agent?: string;
  model?: string;
  instructions: string;
}
