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
import { formatChatAuthor } from "./format-chat-author";
import { useOutsidePointerDown } from "./use-outside-pointer-down";

interface ChatPanelProps {
  office: OfficeState;
  onSend: (text: string, images: MessageImage[], conversationId: string | null) => Promise<SendMessageResponse>;
}

/**
 * The chat with PM and the Claude Code sessions: only its field until it is clicked, then the
 * conversation grows up above it, which a click elsewhere or Escape closes again, or full screen. The field
 * always writes to PM, since a session outside the office is written to in Claude Code; the picker
 * only chooses which conversation to read, and sending turns it back to PM's.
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
  const occupants = Object.values(office.desks).map(({ occupant }) => occupant);
  const agentId = conversationId !== null && !conversationId.startsWith(SESSION_DESK_PREFIX) ? conversationId : null;
  const addressee = agentId === null ? null : formatChatAuthor(agentId, findChatAuthor(office, agentId)).name;

  const close = useCallback(() => {
    setOpen(false);
    setFullscreen(false);
  }, []);
  useOutsidePointerDown(panel, open && !fullscreen, close);

  const send = async (text: string, images: MessageImage[]) => {
    const sent = await onSend(text, images, agentId);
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
        <ChatComposer
          occupants={occupants}
          coordinator={office.coordinator}
          addressee={addressee}
          closed={agentId === null && office.sessionEnded !== null}
          onSend={send}
          onFocus={() => setOpen(true)}
        />
      </div>
    </section>
  );
};
