import type { ChatEntry } from "../office-state/types/chat-entry";

interface ChatBubbleProps {
  entry: ChatEntry;
  fromPerson: boolean;
}

export const ChatBubble = ({ entry, fromPerson }: ChatBubbleProps) => (
  <li className={`flex flex-col gap-0.5 ${fromPerson ? "items-end" : "items-start"}`}>
    <span className="text-xs text-slate-400">{entry.actorId}</span>
    <p
      className={`max-w-[90%] whitespace-pre-wrap rounded-xl px-3 py-2 text-sm ${fromPerson ? "bg-sky-700" : "bg-slate-800"}`}
    >
      {entry.text}
    </p>
  </li>
);
