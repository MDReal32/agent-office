import { type FormEvent, type KeyboardEvent, useEffect, useRef, useState } from "react";

import { describeError } from "../connection/describe-error";
import type { OfficeState } from "../office-state/types/office-state";
import { ChatBubble } from "./ChatBubble";

interface ChatPanelProps {
  office: OfficeState;
  onSend: (text: string) => Promise<void>;
}

export const ChatPanel = ({ office, onSend }: ChatPanelProps) => {
  const [draft, setDraft] = useState("");
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const end = useRef<HTMLDivElement>(null);
  const messageCount = office.chat.length;
  const closed = office.sessionEnded !== null;

  useEffect(() => {
    if (messageCount > 0) {
      end.current?.scrollIntoView({ block: "end" });
    }
  }, [messageCount]);

  const send = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const text = draft.trim();
    if (!text || sending) {
      return;
    }

    setSending(true);
    setError(null);
    try {
      await onSend(text);
      setDraft("");
    } catch (failure) {
      setError(describeError(failure));
    } finally {
      setSending(false);
    }
  };

  const sendOnEnter = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      event.currentTarget.form?.requestSubmit();
    }
  };

  return (
    <section className="flex min-h-0 flex-1 flex-col">
      <div className="min-h-0 flex-1 overflow-y-auto p-4">
        {messageCount === 0 && <p className="text-sm text-slate-400">Write to PM to start the day.</p>}
        <ul className="flex flex-col gap-3">
          {office.chat.map(entry => (
            <ChatBubble
              key={entry.id}
              entry={entry}
              fromPerson={office.desks[entry.actorId]?.occupant.kind === "person"}
            />
          ))}
        </ul>
        {office.turnInProgress && <p className="mt-3 text-xs text-amber-300">PM is working…</p>}
        <div ref={end} />
      </div>
      <form onSubmit={send} className="flex flex-col gap-2 border-t border-slate-800 p-4">
        {closed && (
          <p className="text-sm text-red-400">
            PM's session has {office.sessionEnded === "failed" ? "failed" : "closed"}. Restart the office service to
            talk to PM again.
          </p>
        )}
        {error && <p className="text-sm text-red-400">{error}</p>}
        <textarea
          value={draft}
          onChange={event => setDraft(event.target.value)}
          onKeyDown={sendOnEnter}
          disabled={closed}
          rows={3}
          placeholder="Write to PM. Enter sends, Shift+Enter adds a line."
          className="resize-none rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm outline-none focus:border-sky-500 disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={closed || sending || !draft.trim()}
          className="self-end rounded-lg bg-sky-600 px-4 py-1.5 text-sm font-medium hover:bg-sky-500 disabled:opacity-50"
        >
          {sending ? "Sending" : "Send"}
        </button>
      </form>
    </section>
  );
};
