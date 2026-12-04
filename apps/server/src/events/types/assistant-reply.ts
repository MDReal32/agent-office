import type { SDKAssistantMessage } from "@anthropic-ai/claude-agent-sdk";

/**
 * The part of an SDK assistant message the office reads: who it belongs to and its content blocks.
 */
export interface AssistantReply extends Pick<SDKAssistantMessage, "parent_tool_use_id"> {
  message: Pick<SDKAssistantMessage["message"], "content">;
}
