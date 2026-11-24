import { useState } from "react";

import type { OfficeState } from "../office-state/types/office-state";
import { ChatComposer } from "./ChatComposer";
import { ChatHistory } from "./ChatHistory";
import { ChatStatus } from "./ChatStatus";
import { FLOATING_CARD_CLASS } from "./const";

interface ChatPanelProps {
  office: OfficeState;
  onSend: (text: string) => Promise<void>;
}

export const ChatPanel = ({ office, onSend }: ChatPanelProps) => {
  const [historyOpen, setHistoryOpen] = useState(true);
  const messageCount = office.chat.length;
  const closed = office.sessionEnded !== null;
  const showHistory = historyOpen && messageCount > 0;

  return (
    <section className={`${FLOATING_CARD_CLASS} flex max-h-[40vh] w-full max-w-xl flex-col overflow-hidden`}>
      {showHistory && <ChatHistory office={office} />}
      <ChatComposer closed={closed} onSend={onSend} />
      <footer className="flex items-center justify-between gap-3 border-t border-white/10 px-4 py-2 text-xs">
        <ChatStatus office={office} />
        {messageCount > 0 && (
          <button
            type="button"
            onClick={() => setHistoryOpen(open => !open)}
            className="shrink-0 rounded-lg border border-white/15 px-2.5 py-1 text-neutral-300 hover:bg-white/5 hover:text-neutral-100"
          >
            {historyOpen ? "Hide messages" : `Show messages (${messageCount})`}
          </button>
        )}
      </footer>
    </section>
  );
};
