import { type FormEvent, type KeyboardEvent, useState } from "react";

import { describeError } from "../connection/describe-error";
import { SendIcon } from "./SendIcon";

interface ChatComposerProps {
  closed: boolean;
  onSend: (text: string) => Promise<void>;
}

export const ChatComposer = ({ closed, onSend }: ChatComposerProps) => {
  const [draft, setDraft] = useState("");
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);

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
    <form onSubmit={send} className="flex flex-col gap-1 px-4 py-3">
      <div className="flex items-end gap-3">
        <textarea
          value={draft}
          onChange={event => setDraft(event.target.value)}
          onKeyDown={sendOnEnter}
          disabled={closed}
          rows={1}
          aria-label="Message to PM"
          placeholder="Write to PM…"
          className="field-sizing-content max-h-40 min-h-9 flex-1 resize-none bg-transparent py-1.5 text-[15px] text-neutral-100 outline-none placeholder:text-neutral-500 disabled:opacity-50"
        />
        <span className="pb-2 text-xs text-neutral-500">To PM</span>
        <button
          type="submit"
          aria-label={sending ? "Sending" : "Send"}
          disabled={closed || sending || !draft.trim()}
          className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-(--accent) text-white transition-colors hover:bg-(--accent-strong) disabled:bg-neutral-700 disabled:text-neutral-400"
        >
          <SendIcon />
        </button>
      </div>
      {error && <p className="text-xs text-red-400">{error}</p>}
    </form>
  );
};
