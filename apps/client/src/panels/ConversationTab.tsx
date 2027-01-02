import type { ChatAuthor } from "./types/chat-author";

interface ConversationTabProps {
  author: ChatAuthor;
  working: boolean;
  open: boolean;
  onOpen: () => void;
}

export const ConversationTab = ({ author, working, open, onOpen }: ConversationTabProps) => (
  <button
    type="button"
    aria-pressed={open}
    onClick={onOpen}
    className={`flex min-h-10 shrink-0 cursor-pointer flex-col items-start justify-center rounded-lg px-3 py-1 text-left ${open ? "bg-white/10 text-neutral-100" : "text-neutral-400 hover:bg-white/5 hover:text-neutral-100"}`}
  >
    <span className="flex items-center gap-1.5 whitespace-nowrap text-sm font-medium">
      {author.name}
      {working && (
        <>
          <span className="size-1.5 animate-pulse rounded-full bg-(--accent)" />
          <span className="sr-only">, working</span>
        </>
      )}
    </span>
    {author.role && <span className="whitespace-nowrap text-[11px] text-neutral-400">{author.role}</span>}
  </button>
);
