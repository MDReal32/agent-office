import { cutText } from "./cut-text.mjs";
import { readLatestAssistantText } from "./read-latest-assistant-text.mjs";

/**
 * Before a session's own tool call, what it last said to the founder, so the office can show it as
 * the session works instead of only when the turn ends. Nothing for a subagent's call or another
 * hook event.
 */
export const pickSaidText = hookInput => {
  if (hookInput.hook_event_name !== "PreToolUse" || hookInput.agent_id || !hookInput.transcript_path) {
    return {};
  }

  const said = readLatestAssistantText(hookInput.transcript_path);
  return said ? { assistant_message_id: said.id, assistant_text: cutText(said.text) } : {};
};
