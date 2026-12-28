import { type MessageImage, SESSION_DESK_PREFIX, type SendMessageResponse } from "@agent-office/api";
import { type KeyboardEvent, useCallback, useRef, useState } from "react";

import { latestConversationId } from "../office-state/latest-conversation-id";
import { listConversations } from "../office-state/list-conversations";
import type { OfficeState } from "../office-state/types/office-state";
import { ChatComposer } from "./ChatComposer";
import { ChatHeader } from "./ChatHeader";
import { ChatHistory } from "./ChatHistory";
import {
  CHAT_COMPACT_CLASS,
  CHAT_CONVERSATION_COMPACT_CLASS,
  CHAT_FULLSCREEN_CLASS,
  FLOATING_CARD_CLASS
} from "./const";
import { findChatAuthor } from "./find-chat-author";
import { findCoordinatorName } from "./find-coordinator-name";
import { formatChatAuthor } from "./format-chat-author";
import { SessionNote } from "./SessionNote";
import { useOutsidePointerDown } from "./use-outside-pointer-down";

interface ChatPanelProps {
  office: OfficeState;
  onSend: (text: string, images: MessageImage[], conversationId: string | null) => Promise<SendMessageResponse>;
}

/**
 * The chat with the coordinator and the agents: only its field until it is clicked, then the
 * conversation grows up above it, which a click elsewhere or Escape closes again, or full screen. A
 * Claude Code session outside the office can be read here and is written to in Claude Code, so it has a
 * note in place of the field, until the chat closes or another conversation is picked.
 */
export const ChatPanel = ({ office, onSend }: ChatPanelProps) => {
  const panel = useRef<HTMLElement>(null);
  const [open, setOpen] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [pickedConversation, setPickedConversation] = useState<string | null | undefined>(undefined);
  const conversations = listConversations(office);
  const conversationId =
    pickedConversation !== undefined && conversations.includes(pickedConversation)
      ? pickedConversation
      : latestConversationId(office.chat);
  const occupants = [...office.desks.values()].map(({ occupant }) => occupant);
  const isSession = conversationId?.startsWith(SESSION_DESK_PREFIX) ?? false;
  const addressee =
    conversationId === null ? null : formatChatAuthor(conversationId, findChatAuthor(office, conversationId)).name;
  const coordinatorName = findCoordinatorName(office);

  const close = useCallback(() => {
    setOpen(false);
    setFullscreen(false);
    setPickedConversation(picked => (picked?.startsWith(SESSION_DESK_PREFIX) ? undefined : picked));
  }, []);
  useOutsidePointerDown(panel, open && !fullscreen, close);

  const send = async (text: string, images: MessageImage[]) => {
    const sent = await onSend(text, images, conversationId);
    setPickedConversation(sent.conversationId);
  };

  const closeOnEscape = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") {
      close();
    }
  };

  return (
    <section
      ref={panel}
      aria-label="Chat"
      onKeyDown={closeOnEscape}
      className={`${FLOATING_CARD_CLASS} flex w-full flex-col overflow-hidden transition-[max-width,min-height,max-height] duration-300 ease-out motion-reduce:transition-none ${fullscreen ? CHAT_FULLSCREEN_CLASS : CHAT_COMPACT_CLASS}`}
    >
      <div
        inert={!open}
        className={`grid min-h-0 flex-auto transition-[grid-template-rows] duration-300 ease-out motion-reduce:transition-none ${open ? "grid-rows-[1fr]" : "grid-rows-[0fr]"}`}
      >
        <div className={`flex min-h-0 flex-col overflow-hidden ${fullscreen ? "" : CHAT_CONVERSATION_COMPACT_CLASS}`}>
          <ChatHeader
            conversations={conversations}
            office={office}
            conversationId={conversationId}
            fullscreen={fullscreen}
            onPick={setPickedConversation}
            onToggleFullscreen={() => setFullscreen(value => !value)}
            onClose={close}
          />
          <ChatHistory office={office} conversationId={conversationId} />
        </div>
      </div>
      <div className={open ? "border-t border-white/10" : ""}>
        {isSession && addressee !== null && (
          <SessionNote
            assistant={addressee}
            coordinator={coordinatorName}
            onLeave={() => setPickedConversation(null)}
          />
        )}
        <div hidden={isSession}>
          <ChatComposer
            occupants={occupants}
            coordinator={office.coordinator}
            addressee={addressee}
            coordinatorName={coordinatorName}
            onSend={send}
            onFocus={() => setOpen(true)}
          />
        </div>
      </div>
    </section>
  );
};
