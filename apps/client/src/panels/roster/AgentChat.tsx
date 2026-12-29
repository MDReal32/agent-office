import { type FormEvent, type KeyboardEvent, useEffect, useRef } from "react";

import { SendIcon } from "../SendIcon";
import { ChatMessage } from "./ChatMessage";
import type { ChatEntry } from "./types/chat-entry";

interface AgentChatProps {
  text: string;
  onTextChange: (text: string) => void;
  entries: ChatEntry[];
  asking: boolean;
  error: string | null;
  onAsk: (text: string) => void;
}

/**
 * The column beside the agent form where the founder tells Claude what to change.
 */
export const AgentChat = ({ text, onTextChange, entries, asking, error, onAsk }: AgentChatProps) => {
  const end = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (entries.length > 0) {
      end.current?.scrollIntoView({ block: "end" });
    }
  }, [entries]);

  const send = (event?: FormEvent) => {
    event?.preventDefault();
    if (text.trim() === "" || asking) {
      return;
    }
    onAsk(text.trim());
    onTextChange("");
  };

  const sendOnEnter = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Enter" && !event.shiftKey) {
      send(event);
    }
  };

  return (
    <aside className="flex min-h-48 flex-col phone:shrink-0 border-white/10 border-b bg-white/[0.03] beside:min-h-0 beside:w-64 beside:shrink-0 beside:border-r beside:border-b-0">
      <div className="px-4 pt-4 pb-2">
        <h3 className="text-sm font-medium text-neutral-100">Claude</h3>
        <p className="text-xs text-neutral-500">Says what to change, and the form follows.</p>
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-4 py-2 phone:max-h-60">
        {entries.length === 0 && (
          <p className="text-xs text-neutral-500">
            Try "make it read only", "move it to a QA department" or "give it a stricter review checklist".
          </p>
        )}
        {entries.map(({ key, message }) => (
          <ChatMessage key={key} message={message} />
        ))}
        {asking && <p className="self-start text-xs text-neutral-400">Claude is changing it…</p>}
        {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
        <div ref={end} />
      </div>
      <form onSubmit={send} className="flex items-end gap-2 border-white/10 border-t p-3">
        <textarea
          value={text}
          onChange={event => onTextChange(event.target.value)}
          onKeyDown={sendOnEnter}
          rows={2}
          placeholder="Ask Claude to change it…"
          className="min-w-0 flex-1 resize-none rounded-lg border border-white/10 bg-neutral-800 px-2 py-1 text-xs text-neutral-100 focus:border-sky-500 focus:outline-none"
        />
        <button
          type="submit"
          disabled={asking || text.trim() === ""}
          aria-label="Send to Claude"
          className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-sky-600 text-white hover:bg-sky-500 disabled:bg-neutral-700 disabled:text-neutral-400"
        >
          <SendIcon />
        </button>
      </form>
    </aside>
  );
};
