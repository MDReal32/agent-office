import { CHAT_IMAGE_MEDIA_TYPE, MAX_MESSAGE_IMAGES, type MessageImage, type Occupant } from "@agent-office/api";
import {
  type ClipboardEvent,
  type DragEvent,
  type FormEvent,
  type KeyboardEvent,
  useLayoutEffect,
  useRef,
  useState
} from "react";
import { v7 as uuidv7 } from "uuid";

import { describeError } from "../connection/describe-error";
import { composerPlaceholder } from "./composer-placeholder";
import { useUnsavedWarning } from "./form/use-unsaved-warning";
import { ImageIcon } from "./ImageIcon";
import { AttachedImages } from "./images/AttachedImages";
import { readMessageImage } from "./images/read-message-image";
import type { AttachedImage } from "./images/types/attached-image";
import { MentionMenu } from "./MentionMenu";
import { findActiveMention } from "./mention/find-active-mention";
import { insertMention } from "./mention/insert-mention";
import { listMentionCandidates } from "./mention/list-mention-candidates";
import { SendIcon } from "./SendIcon";

interface ChatComposerProps {
  occupants: Occupant[];
  coordinator: string;
  addressee: string | null;
  repository: string | null;
  coordinatorName: string;
  onSend: (text: string, images: MessageImage[]) => Promise<void>;
  onFocus: () => void;
}

export const ChatComposer = ({
  occupants,
  coordinator,
  addressee,
  repository,
  coordinatorName,
  onSend,
  onFocus
}: ChatComposerProps) => {
  const field = useRef<HTMLTextAreaElement>(null);
  const picker = useRef<HTMLInputElement>(null);
  const [draft, setDraft] = useState("");
  const [attached, setAttached] = useState<AttachedImage[]>([]);
  const [caret, setCaret] = useState(0);
  const [pendingCaret, setPendingCaret] = useState<number | null>(null);
  const [highlighted, setHighlighted] = useState(0);
  const [mentionDismissed, setMentionDismissed] = useState(false);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useUnsavedWarning(draft.trim() !== "" || attached.length > 0);
  const mention = mentionDismissed || addressee !== null ? null : findActiveMention(draft, caret);
  const candidates = mention ? listMentionCandidates(occupants, coordinator, mention.query) : [];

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

  const attach = async (files: File[]) => {
    const images = files.filter(({ type }) => type.startsWith("image/"));
    if (images.length === 0) {
      return;
    }
    if (attached.length + images.length > MAX_MESSAGE_IMAGES) {
      setError(`A message can carry up to ${MAX_MESSAGE_IMAGES} images.`);
      return;
    }

    setError(null);
    try {
      const read = await Promise.all(
        images.map(async file => ({
          key: uuidv7(),
          previewUrl: URL.createObjectURL(file),
          image: await readMessageImage(file)
        }))
      );
      setAttached(current => [...current, ...read]);
    } catch (failure) {
      setError(describeError(failure));
    }
  };

  const detach = (key: string) => {
    setAttached(current =>
      current.filter(image => {
        if (image.key === key) {
          URL.revokeObjectURL(image.previewUrl);
        }
        return image.key !== key;
      })
    );
  };

  const pasteImages = (event: ClipboardEvent<HTMLTextAreaElement>) => {
    const files = [...event.clipboardData.files];
    if (files.some(({ type }) => type.startsWith("image/"))) {
      event.preventDefault();
      void attach(files);
    }
  };

  const allowDrop = (event: DragEvent<HTMLFormElement>) => {
    if (event.dataTransfer.types.includes("Files")) {
      event.preventDefault();
    }
  };

  const dropImages = (event: DragEvent<HTMLFormElement>) => {
    event.preventDefault();
    onFocus();
    void attach([...event.dataTransfer.files]);
  };

  const send = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const text = draft.trim();
    if ((!text && attached.length === 0) || sending) {
      return;
    }

    setSending(true);
    setError(null);
    try {
      await onSend(
        text,
        attached.map(({ image }) => image)
      );
      edit("", 0);
      for (const { previewUrl } of attached) {
        URL.revokeObjectURL(previewUrl);
      }
      setAttached([]);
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
    <form onSubmit={send} onDragOver={allowDrop} onDrop={dropImages} className="flex flex-col">
      {candidates.length > 0 && <MentionMenu candidates={candidates} highlighted={highlighted} onPick={pick} />}
      {attached.length > 0 && <AttachedImages images={attached} onRemove={detach} />}
      <div className="flex items-end gap-2 px-4 py-3">
        <input
          ref={picker}
          type="file"
          accept={CHAT_IMAGE_MEDIA_TYPE.join(",")}
          multiple
          hidden
          onChange={event => {
            void attach([...(event.target.files ?? [])]);
            event.target.value = "";
          }}
        />
        <button
          type="button"
          aria-label="Attach images"
          disabled={attached.length >= MAX_MESSAGE_IMAGES}
          onClick={() => picker.current?.click()}
          className="flex size-9 shrink-0 items-center justify-center rounded-lg text-neutral-400 transition-colors hover:bg-white/5 hover:text-neutral-200 disabled:text-neutral-600 disabled:hover:bg-transparent"
        >
          <ImageIcon />
        </button>
        <textarea
          ref={field}
          value={draft}
          onChange={event => edit(event.target.value, event.target.selectionStart)}
          onSelect={event => setCaret(event.currentTarget.selectionStart)}
          onKeyDown={handleKey}
          onPaste={pasteImages}
          onFocus={onFocus}
          onClick={onFocus}
          rows={1}
          aria-label={`Message to ${repository === null ? (addressee ?? coordinatorName) : coordinatorName}`}
          placeholder={composerPlaceholder(addressee, coordinatorName, repository)}
          className="field-sizing-content max-h-40 min-h-9 flex-1 resize-none bg-transparent py-1.5 text-[15px] text-neutral-100 outline-none placeholder:text-neutral-500"
        />
        <button
          type="submit"
          aria-label={sending ? "Sending" : "Send"}
          disabled={sending || (!draft.trim() && attached.length === 0)}
          className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-(--accent) text-white transition-colors hover:bg-(--accent-strong) disabled:bg-neutral-700 disabled:text-neutral-400"
        >
          <SendIcon />
        </button>
      </div>
      {error && <p className="px-4 pb-3 text-xs text-red-400">{error}</p>}
    </form>
  );
};
