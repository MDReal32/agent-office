import type { OfficeState } from "../office-state/types/office-state";
import { ExpandIcon } from "./ExpandIcon";
import { findChatAuthor } from "./find-chat-author";
import { findCoordinatorName } from "./find-coordinator-name";
import { formatConversationName } from "./format-conversation-name";
import { MinimizeIcon } from "./MinimizeIcon";
import { ShrinkIcon } from "./ShrinkIcon";

interface ChatHeaderProps {
  conversations: (string | null)[];
  office: OfficeState;
  conversationId: string | null;
  fullscreen: boolean;
  onPick: (conversationId: string | null) => void;
  onToggleFullscreen: () => void;
  onClose: () => void;
}

export const ChatHeader = ({
  conversations,
  office,
  conversationId,
  fullscreen,
  onPick,
  onToggleFullscreen,
  onClose
}: ChatHeaderProps) => (
  <header className="flex items-center gap-1 border-b border-white/10 py-2 pr-2 pl-4">
    <select
      aria-label="Conversation"
      value={conversationId ?? ""}
      onChange={event => onPick(event.target.value || null)}
      className="min-w-0 flex-1 cursor-pointer truncate bg-transparent text-sm font-medium text-neutral-100 outline-none"
    >
      {conversations.map(id => (
        <option key={id ?? ""} value={id ?? ""}>
          {formatConversationName(
            id,
            id === null ? undefined : findChatAuthor(office, id),
            findCoordinatorName(office)
          )}
        </option>
      ))}
    </select>
    <button
      type="button"
      aria-label={fullscreen ? "Leave full screen" : "Full screen"}
      title={fullscreen ? "Leave full screen" : "Full screen"}
      onClick={onToggleFullscreen}
      className="flex size-8 items-center justify-center rounded-lg text-neutral-400 hover:bg-white/5 hover:text-neutral-100"
    >
      {fullscreen ? <ShrinkIcon /> : <ExpandIcon />}
    </button>
    <button
      type="button"
      aria-label="Minimise the chat"
      title="Minimise the chat"
      onClick={onClose}
      className="flex size-8 items-center justify-center rounded-lg text-neutral-400 hover:bg-white/5 hover:text-neutral-100"
    >
      <MinimizeIcon />
    </button>
  </header>
);
