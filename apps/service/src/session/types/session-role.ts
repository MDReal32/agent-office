import type { Settings } from "@anthropic-ai/claude-agent-sdk";

/**
 * What a session's main thread is: an agent from the workspace's agent files, or Claude Code's own
 * with a model, what the office adds to its system prompt, and the settings it lays over the project's.
 */
export interface SessionRole {
  agent?: string;
  model?: string;
  instructions: string;
  settings?: Settings;
}
