import type { MessageImage, SendMessageResponse } from "@agent-office/api";
import { type KeyboardEvent, memo, useCallback, useEffect, useRef, useState } from "react";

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
import type { ChatRequest } from "./types/chat-request";
import { useOutsidePointerDown } from "./use-outside-pointer-down";

interface ChatPanelProps {
  office: OfficeState;
  request: ChatRequest | null;
  onSend: (text: string, images: MessageImage[], conversationId: string | null) => Promise<SendMessageResponse>;
}

/**
 * The chat with the coordinator and the agents: only its field until it is clicked, then the
 * conversation grows up above it, which a click elsewhere or Escape closes again, or full screen. It opens
 * with the office's coordinator until somebody else is picked. What is written to the coordinator of one
 * of a home's repositories goes to the master, whose chat opens with it. A new `request` opens it from elsewhere
 * on the page.
 */
export const ChatPanel = memo(({ office, request, onSend }: ChatPanelProps) => {
  const panel = useRef<HTMLElement>(null);
  const [open, setOpen] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [pickedConversation, setPickedConversation] = useState<string | null>(null);
  const conversations = listConversations(office);
  const known = [...conversations.coordinators, ...conversations.agents];
  const conversationId = known.includes(pickedConversation) ? pickedConversation : null;
  const occupants = [...office.desks.values()].map(({ occupant }) => occupant);
  const partner = conversationId === null ? undefined : findChatAuthor(office, conversationId);
  const addressee = conversationId === null ? null : formatChatAuthor(conversationId, partner).name;
  const coordinatorName = findCoordinatorName(office);

  const close = useCallback(() => {
    setOpen(false);
    setFullscreen(false);
  }, []);
  useOutsidePointerDown(panel, open && !fullscreen, close);

  useEffect(() => {
    if (request) {
      setPickedConversation(request.conversationId);
      setOpen(true);
    }
  }, [request]);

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
        <ChatComposer
          occupants={occupants}
          coordinator={office.coordinator}
          addressee={addressee}
          repository={partner?.coordination?.repository ?? null}
          coordinatorName={coordinatorName}
          onSend={send}
          onFocus={() => setOpen(true)}
        />
      </div>
    </section>
  );
});
