import { useEffect, useRef } from "react";

import type { OfficeState } from "../office-state/types/office-state";
import { ChatBubble } from "./ChatBubble";
import { ChatStatus } from "./ChatStatus";
import { STICK_TO_END_PX } from "./const";
import { findChatAuthor } from "./find-chat-author";
import { findCoordinatorName } from "./find-coordinator-name";
import { PlanCard } from "./PlanCard";

interface ChatHistoryProps {
  office: OfficeState;
  conversationId: string | null;
}

export const ChatHistory = ({ office, conversationId }: ChatHistoryProps) => {
  const scroller = useRef<HTMLDivElement>(null);
  const entries = office.chat.filter(entry => entry.conversationId === conversationId);
  const drafts = office.drafts.filter(draft => draft.conversationId === conversationId);
  const lastId = entries.at(-1)?.id;
  const draftLength = drafts.reduce((length, draft) => length + draft.text.length, 0);
  const stuckToEnd = useRef(true);
  const plan = office.plans.get(conversationId ?? office.coordinator);
  const planShape = plan?.map(({ status }) => status).join(",") ?? "";

  useEffect(() => {
    if ((lastId !== undefined || draftLength > 0 || planShape !== "") && stuckToEnd.current && scroller.current) {
      scroller.current.scrollTop = scroller.current.scrollHeight;
    }
  }, [lastId, draftLength, planShape]);

  const followEnd = () => {
    const box = scroller.current;
    if (box) {
      stuckToEnd.current = box.scrollHeight - box.scrollTop - box.clientHeight < STICK_TO_END_PX;
    }
  };

  return (
    <div
      ref={scroller}
      onScroll={followEnd}
      className="flex min-h-0 flex-auto flex-col gap-3 overflow-x-hidden overflow-y-auto px-4 py-3"
    >
      {entries.length === 0 && drafts.length === 0 && !plan && (
        <p className="text-sm text-neutral-500">
          {conversationId === null
            ? `Write to ${findCoordinatorName(office)} to start the day, or type @ to ask an agent directly.`
            : "Nothing said in this session yet."}
        </p>
      )}
      <ul className="flex flex-col gap-3">
        {entries.map(entry => (
          <ChatBubble key={entry.id} entry={entry} author={findChatAuthor(office, entry.actorId)} />
        ))}
        {drafts.map(draft => (
          <ChatBubble
            key={`draft-${draft.actorId}`}
            entry={{ ...draft, id: -1 }}
            author={findChatAuthor(office, draft.actorId)}
            streaming
          />
        ))}
      </ul>
      {plan && <PlanCard items={plan} />}
      {drafts.length === 0 && <ChatStatus office={office} conversationId={conversationId} />}
    </div>
  );
};
