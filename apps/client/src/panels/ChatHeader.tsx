import type { Conversations } from "../office-state/types/conversations";
import type { OfficeState } from "../office-state/types/office-state";
import { ConversationTabs } from "./ConversationTabs";
import { ExpandIcon } from "./ExpandIcon";
import { MinimizeIcon } from "./MinimizeIcon";
import { ShrinkIcon } from "./ShrinkIcon";

interface ChatHeaderProps {
  conversations: Conversations;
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
  <header className="flex items-center gap-1 border-b border-white/10 p-2">
    <ConversationTabs office={office} conversations={conversations} conversationId={conversationId} onOpen={onPick} />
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
