import type { AgentDraftAuthor } from "./agent-draft-author";

/**
 * One message of the conversation in which a person and Claude shape an agent.
 */
export interface AgentDraftMessage {
  author: AgentDraftAuthor;
  text: string;
}
