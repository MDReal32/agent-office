import type { PromptQueue } from "../prompt-queue";
import type { AgentSession } from "./agent-session";

/**
 * An agent's own Claude Code session, which the founder writes to directly, and the queue its
 * messages go in.
 */
export interface AgentConversation {
  prompts: PromptQueue;
  session: AgentSession;
}
