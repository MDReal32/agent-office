import {
  AGENT_DRAFT_AUTHOR,
  type AgentDraft,
  type AgentDraftAnswer,
  type AgentDraftMessage,
  type AgentDraftRequest
} from "@agent-office/api";
import { useState } from "react";

import { describeError } from "../../connection/describe-error";
import { toChatEntry } from "./to-chat-entry";

/**
 * The conversation with Claude about one agent. Each message goes with the agent as the form holds it
 * then, and Claude's answer is handed to `onAnswer` to fill the form.
 */
export const useAgentDraftChat = (
  initialMessages: AgentDraftMessage[],
  editing: string | null,
  onAsk: (request: AgentDraftRequest) => Promise<AgentDraftAnswer>,
  onAnswer: (answer: AgentDraftAnswer) => void
) => {
  const [entries, setEntries] = useState(() => initialMessages.map(toChatEntry));
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const ask = async (text: string, current: AgentDraft) => {
    const founderEntry = toChatEntry({ author: AGENT_DRAFT_AUTHOR.founder, text });
    const asked = [...entries, founderEntry];
    setEntries(asked);
    setAsking(true);
    setError(null);
    try {
      const answer = await onAsk({ messages: asked.map(({ message }) => message), current, editing });
      setEntries([...asked, toChatEntry({ author: AGENT_DRAFT_AUTHOR.claude, text: answer.reply })]);
      onAnswer(answer);
    } catch (failure) {
      setError(describeError(failure));
    } finally {
      setAsking(false);
    }
  };

  return { entries, asking, error, ask };
};
