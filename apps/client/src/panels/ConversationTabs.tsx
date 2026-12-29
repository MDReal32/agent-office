import type { Conversations } from "../office-state/types/conversations";
import type { OfficeState } from "../office-state/types/office-state";
import { ConversationTab } from "./ConversationTab";
import { findChatAuthor } from "./find-chat-author";
import { formatChatAuthor } from "./format-chat-author";

interface ConversationTabsProps {
  office: OfficeState;
  conversations: Conversations;
  conversationId: string | null;
  onOpen: (conversationId: string | null) => void;
}

/**
 * Everyone to talk to, in one row that scrolls sideways: the coordinators first, then the other agents.
 */
export const ConversationTabs = ({ office, conversations, conversationId, onOpen }: ConversationTabsProps) => {
  const tab = (id: string | null) => {
    const actorId = id ?? office.coordinator;

    return (
      <ConversationTab
        key={actorId}
        author={formatChatAuthor(actorId, findChatAuthor(office, actorId))}
        working={office.desks.get(actorId)?.status === "working"}
        open={id === conversationId}
        onOpen={() => onOpen(id)}
      />
    );
  };

  return (
    <nav
      aria-label="Conversations"
      className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto [scrollbar-width:none]"
    >
      {conversations.coordinators.map(tab)}
      {conversations.agents.length > 0 && <span className="mx-1 h-6 w-px shrink-0 bg-white/15" />}
      {conversations.agents.map(tab)}
    </nav>
  );
};
