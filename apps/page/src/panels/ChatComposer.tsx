import type { Occupant } from "@example-org/office-api";
import { type FormEvent, type KeyboardEvent, useLayoutEffect, useRef, useState } from "react";

import { describeError } from "../connection/describe-error";
import { MentionMenu } from "./MentionMenu";
import { findActiveMention } from "./mention/find-active-mention";
import { insertMention } from "./mention/insert-mention";
import { listMentionCandidates } from "./mention/list-mention-candidates";
import { SendIcon } from "./SendIcon";

interface ChatComposerProps {
  occupants: Occupant[];
  closed: boolean;
  onSend: (text: string) => Promise<void>;
  onFocus: () => void;
}

export const ChatComposer = ({ occupants, closed, onSend, onFocus }: ChatComposerProps) => {
  const field = useRef<HTMLTextAreaElement>(null);
  const [draft, setDraft] = useState("");
  const [caret, setCaret] = useState(0);
  const [pendingCaret, setPendingCaret] = useState<number | null>(null);
  const [highlighted, setHighlighted] = useState(0);
  const [mentionDismissed, setMentionDismissed] = useState(false);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const mention = mentionDismissed ? null : findActiveMention(draft, caret);
  const candidates = mention ? listMentionCandidates(occupants, mention.query) : [];

  useLayoutEffect(() => {
    if (pendingCaret !== null) {
      field.current?.setSelectionRange(pendingCaret, pendingCaret);
      setPendingCaret(null);
    }
  }, [pendingCaret]);

  const edit = (text: string, at: number) => {
    setDraft(text);
    setCaret(at);
    setHighlighted(0);
    setMentionDismissed(false);
  };

  const pick = (agentId: string) => {
    if (!mention) {
      return;
    }

    const next = insertMention(draft, caret, mention, agentId);
    edit(next.text, next.caret);
    setPendingCaret(next.caret);
  };

  const send = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const text = draft.trim();
    if (!text || sending || closed) {
      return;
    }

    setSending(true);
    setError(null);
    try {
      await onSend(text);
      edit("", 0);
    } catch (failure) {
      setError(describeError(failure));
    } finally {
      setSending(false);
    }
  };

  const handleMentionKey = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const step = event.key === "ArrowDown" ? 1 : -1;
      setHighlighted(index => (index + step + candidates.length) % candidates.length);
      return true;
    }

    if (event.key === "Enter" || event.key === "Tab") {
      event.preventDefault();
      pick(candidates[highlighted]?.id ?? "");
      return true;
    }

    if (event.key === "Escape") {
      event.stopPropagation();
      setMentionDismissed(true);
      return true;
    }

    return false;
  };

  const handleKey = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (candidates.length > 0 && handleMentionKey(event)) {
      return;
    }

    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      event.currentTarget.form?.requestSubmit();
    }
  };

  return (
    <form onSubmit={send} className="flex flex-col">
      {candidates.length > 0 && <MentionMenu candidates={candidates} highlighted={highlighted} onPick={pick} />}
      <div className="flex items-end gap-3 px-4 py-3">
        <textarea
          ref={field}
          value={draft}
          onChange={event => edit(event.target.value, event.target.selectionStart)}
          onSelect={event => setCaret(event.currentTarget.selectionStart)}
          onKeyDown={handleKey}
          onFocus={onFocus}
          onClick={onFocus}
          rows={1}
          aria-label="Message to PM"
          placeholder={closed ? "PM's session has ended. Open the chat to read." : "Write to PM, or @ an agent…"}
          className="field-sizing-content max-h-40 min-h-9 flex-1 resize-none bg-transparent py-1.5 text-[15px] text-neutral-100 outline-none placeholder:text-neutral-500"
        />
        <button
          type="submit"
          aria-label={sending ? "Sending" : "Send"}
          disabled={closed || sending || !draft.trim()}
          className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-(--accent) text-white transition-colors hover:bg-(--accent-strong) disabled:bg-neutral-700 disabled:text-neutral-400"
        >
          <SendIcon />
        </button>
      </div>
      {error && <p className="px-4 pb-3 text-xs text-red-400">{error}</p>}
    </form>
  );
};
