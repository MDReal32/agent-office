import type { ChatEntry } from "../office-state/types/chat-entry";
import type { NamedOccupant } from "../scene/types/named-occupant";
import { formatChatAuthor } from "./format-chat-author";
import { formatInitials } from "./format-initials";
import { ChatImages } from "./images/ChatImages";

interface ChatBubbleProps {
  entry: ChatEntry;
  author: NamedOccupant | undefined;
  streaming?: boolean;
}

export const ChatBubble = ({ entry, author, streaming = false }: ChatBubbleProps) => {
  const { name, role } = formatChatAuthor(entry.actorId, author);
  const fromPerson = author?.kind === "person";

  return (
    <li className={`flex items-start gap-2 ${fromPerson ? "flex-row-reverse" : ""}`}>
      <span
        aria-hidden="true"
        className={`flex size-7 shrink-0 items-center justify-center rounded-full text-[11px] font-semibold text-white ${fromPerson ? "bg-(--accent)" : "bg-neutral-700"}`}
      >
        {formatInitials(name)}
      </span>
      <div className={`flex min-w-0 max-w-[85%] flex-col gap-0.5 ${fromPerson ? "items-end" : "items-start"}`}>
        <span className="text-xs font-medium text-neutral-300">
          {name}
          {role && <span className="font-normal text-neutral-500"> · {role}</span>}
        </span>
        {entry.imageIds && <ChatImages imageIds={entry.imageIds} />}
        {(entry.text || streaming) && (
          <p
            className={`whitespace-pre-wrap break-words rounded-xl px-3 py-2 text-sm text-neutral-100 ${fromPerson ? "bg-neutral-700" : "bg-white/5"}`}
          >
            {entry.text}
            {streaming && (
              <span
                aria-hidden="true"
                className="ml-0.5 inline-block h-3.5 w-1.5 translate-y-0.5 animate-pulse rounded-sm bg-(--accent)"
              />
            )}
          </p>
        )}
      </div>
    </li>
  );
};
