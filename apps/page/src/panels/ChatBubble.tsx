import type { Occupant } from "@example-org/office-api";

import type { ChatEntry } from "../office-state/types/chat-entry";
import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";
import { formatInitials } from "./format-initials";

interface ChatBubbleProps {
  entry: ChatEntry;
  author: Occupant | undefined;
}

export const ChatBubble = ({ entry, author }: ChatBubbleProps) => {
  const name = author ? formatPersonName(author) : entry.actorId;
  const role = author?.person ? formatOccupantName(author) : null;
  const fromPerson = author?.kind === "person";

  return (
    <li className={`flex items-start gap-2 ${fromPerson ? "flex-row-reverse" : ""}`}>
      <span
        aria-hidden="true"
        className={`flex size-8 shrink-0 items-center justify-center rounded-full text-xs font-semibold ${fromPerson ? "bg-sky-600" : "bg-slate-700"}`}
      >
        {formatInitials(name)}
      </span>
      <div className={`flex min-w-0 max-w-[85%] flex-col gap-0.5 ${fromPerson ? "items-end" : "items-start"}`}>
        <span className="text-xs font-medium text-slate-300">
          {name}
          {role && <span className="font-normal text-slate-500"> · {role}</span>}
        </span>
        <p
          className={`whitespace-pre-wrap break-words rounded-xl px-3 py-2 text-sm ${fromPerson ? "bg-sky-700" : "bg-slate-800"}`}
        >
          {entry.text}
        </p>
      </div>
    </li>
  );
};
