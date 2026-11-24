import { useEffect, useRef } from "react";

import type { OfficeState } from "../office-state/types/office-state";
import { ChatBubble } from "./ChatBubble";

interface ChatHistoryProps {
  office: OfficeState;
}

export const ChatHistory = ({ office }: ChatHistoryProps) => {
  const end = useRef<HTMLDivElement>(null);
  const messageCount = office.chat.length;

  useEffect(() => {
    if (messageCount > 0) {
      end.current?.scrollIntoView({ block: "end" });
    }
  }, [messageCount]);

  return (
    <div className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto border-b border-white/10 px-4 py-3">
      <ul className="flex flex-col gap-3">
        {office.chat.map(entry => (
          <ChatBubble key={entry.id} entry={entry} author={office.desks[entry.actorId]?.occupant} />
        ))}
      </ul>
      <div ref={end} />
    </div>
  );
};
