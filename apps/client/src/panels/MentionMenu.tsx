import type { Occupant } from "@agent-office/api";

import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";

interface MentionMenuProps {
  candidates: Occupant[];
  highlighted: number;
  onPick: (agentId: string) => void;
}

export const MentionMenu = ({ candidates, highlighted, onPick }: MentionMenuProps) => (
  <ul aria-label="Agents" className="flex flex-col gap-0.5 border-b border-white/10 p-1.5">
    {candidates.map((occupant, index) => (
      <li key={occupant.id}>
        <button
          type="button"
          onPointerDown={event => event.preventDefault()}
          onClick={() => onPick(occupant.id)}
          className={`flex w-full items-baseline gap-2 rounded-lg px-2.5 py-1.5 text-left text-sm ${index === highlighted ? "bg-white/10 text-neutral-100" : "text-neutral-300 hover:bg-white/5"}`}
        >
          <span className="truncate font-medium">{formatPersonName(occupant)}</span>
          {occupant.person && <span className="text-xs text-neutral-500">{formatOccupantName(occupant)}</span>}
          <span className="ml-auto truncate text-xs text-neutral-500">@{occupant.id}</span>
        </button>
      </li>
    ))}
  </ul>
);
