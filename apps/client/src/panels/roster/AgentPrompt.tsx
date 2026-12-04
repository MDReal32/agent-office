import {
  AGENT_DRAFT_AUTHOR,
  type AgentDraft,
  type AgentDraftAnswer,
  type AgentDraftMessage,
  type AgentDraftRequest
} from "@agent-office/api";
import { type FormEvent, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { SendIcon } from "../SendIcon";

interface AgentPromptProps {
  onAsk: (request: AgentDraftRequest) => Promise<AgentDraftAnswer>;
  onDrafted: (draft: AgentDraft, messages: AgentDraftMessage[]) => void;
}

/**
 * Where a new agent starts: the founder says what agent they want, and Claude's draft opens in the
 * agent form, room and department included.
 */
export const AgentPrompt = ({ onAsk, onDrafted }: AgentPromptProps) => {
  const [text, setText] = useState("");
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const draft = async (event: FormEvent) => {
    event.preventDefault();
    const asked = [{ author: AGENT_DRAFT_AUTHOR.founder, text: text.trim() }];
    setAsking(true);
    setError(null);
    try {
      const { reply, ...drafted } = await onAsk({ messages: asked, current: null, editing: null });
      onDrafted(drafted, [...asked, { author: AGENT_DRAFT_AUTHOR.claude, text: reply }]);
    } catch (failure) {
      setError(describeError(failure));
    } finally {
      setAsking(false);
    }
  };

  return (
    <form onSubmit={draft} className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2 rounded-xl border border-white/10 bg-neutral-800/80 py-1 pr-1 pl-3 focus-within:border-sky-500">
        <input
          value={text}
          onChange={event => setText(event.target.value)}
          disabled={asking}
          required
          placeholder="I want an agent that…"
          className="min-w-0 flex-1 bg-transparent text-sm text-neutral-100 placeholder:text-neutral-500 focus:outline-none"
        />
        <button
          type="submit"
          disabled={asking || text.trim() === ""}
          aria-label="Draft with Claude"
          className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-sky-600 text-white hover:bg-sky-500 disabled:bg-neutral-700 disabled:text-neutral-400"
        >
          <SendIcon />
        </button>
      </div>
      {asking && <p className="text-xs text-neutral-400">Claude is drafting the agent…</p>}
      {error && <p className="text-xs text-red-400">{error}</p>}
    </form>
  );
};
