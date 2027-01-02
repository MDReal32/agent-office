import type { RosterAgent } from "@agent-office/api";
import { type FormEvent, useState } from "react";

import { formatOccupantName } from "../../scene/format-occupant-name";
import { formatRoomName } from "../../scene/format-room-name";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { BUTTON_CLASS, FIELD_CLASS } from "../form/const";
import { useAgentTemplates } from "./use-agent-templates";

interface AgentTemplatesProps {
  keeper: OfficeSessionKeeper;
  agents: RosterAgent[];
  onPick: (template: RosterAgent) => void;
}

/**
 * Picks one of the office's templates to start a new agent from, grouped by department. A role the
 * office already has can't be picked again. The button opens it, since a closed list changes its choice
 * with every key.
 */
export const AgentTemplates = ({ keeper, agents, onPick }: AgentTemplatesProps) => {
  const { templates, error } = useAgentTemplates(keeper);
  const [chosenId, setChosenId] = useState("");
  const departments = [...new Set(templates.map(({ department }) => department ?? ""))];
  const isTaken = (id: string) => agents.some(agent => agent.id === id);
  const chosen = templates.find(({ id }) => id === chosenId && !isTaken(id));

  const start = (event: FormEvent) => {
    event.preventDefault();
    if (chosen) {
      onPick(chosen);
    }
  };

  if (error) {
    return <p className="wrap-anywhere text-red-400 text-xs">{error}</p>;
  }

  return (
    <form onSubmit={start} className="flex items-center gap-1">
      <select
        aria-label="Template for a new agent"
        value={chosen ? chosenId : ""}
        onChange={event => setChosenId(event.target.value)}
        disabled={templates.length === 0}
        className={`${FIELD_CLASS} min-w-0 flex-1`}
      >
        <option value="">Or pick a template…</option>
        {departments.map(department => (
          <optgroup key={department} label={formatRoomName(department)}>
            {templates
              .filter(template => (template.department ?? "") === department)
              .map(({ id, person }) => (
                <option key={id} value={id} disabled={isTaken(id)}>
                  {formatOccupantName({ id, department: null })}
                  {person && `, ${person.name}`}
                </option>
              ))}
          </optgroup>
        ))}
      </select>
      <button type="submit" disabled={!chosen} className={`${BUTTON_CLASS} disabled:opacity-40`}>
        Start from it
      </button>
    </form>
  );
};
