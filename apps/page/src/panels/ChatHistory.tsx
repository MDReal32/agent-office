import { useEffect, useRef } from "react";

import type { OfficeState } from "../office-state/types/office-state";
import { ChatBubble } from "./ChatBubble";
import { ChatStatus } from "./ChatStatus";
import { findChatAuthor } from "./find-chat-author";

interface ChatHistoryProps {
  office: OfficeState;
  conversationId: string | null;
}

export const ChatHistory = ({ office, conversationId }: ChatHistoryProps) => {
  const scroller = useRef<HTMLDivElement>(null);
  const entries = office.chat.filter(entry => entry.conversationId === conversationId);
  const lastId = entries.at(-1)?.id;

  useEffect(() => {
    if (lastId !== undefined && scroller.current) {
      scroller.current.scrollTop = scroller.current.scrollHeight;
    }
  }, [lastId]);

  return (
    <div ref={scroller} className="flex min-h-0 flex-auto flex-col gap-3 overflow-x-hidden overflow-y-auto px-4 py-3">
      {entries.length === 0 && (
        <p className="text-sm text-neutral-500">
          {conversationId === null
            ? "Write to PM to start the day, or type @ to ask an agent directly."
            : "Nothing said in this session yet."}
        </p>
      )}
      <ul className="flex flex-col gap-3">
        {entries.map(entry => (
          <ChatBubble key={entry.id} entry={entry} author={findChatAuthor(office, entry.actorId)} />
        ))}
      </ul>
      <ChatStatus office={office} conversationId={conversationId} />
    </div>
  );
};
