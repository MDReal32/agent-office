import type { RosterAgent } from "@agent-office/api";

import { formatOccupantName } from "../../scene/format-occupant-name";
import { formatRoomName } from "../../scene/format-room-name";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { FIELD_CLASS } from "./const";
import { useAgentTemplates } from "./use-agent-templates";

interface AgentTemplatesProps {
  keeper: OfficeSessionKeeper;
  agents: RosterAgent[];
  onPick: (template: RosterAgent) => void;
}

/**
 * Picks one of the office's templates to start a new agent from, grouped by department. A role the
 * office already has can't be picked again.
 */
export const AgentTemplates = ({ keeper, agents, onPick }: AgentTemplatesProps) => {
  const { templates, error } = useAgentTemplates(keeper);
  const departments = [...new Set(templates.map(({ department }) => department ?? ""))];

  const pick = (templateId: string) => {
    const template = templates.find(({ id }) => id === templateId);
    if (template) {
      onPick(template);
    }
  };

  if (error) {
    return <p className="wrap-anywhere text-red-400 text-xs">{error}</p>;
  }

  return (
    <select
      aria-label="Start from a template"
      value=""
      onChange={event => pick(event.target.value)}
      disabled={templates.length === 0}
      className={FIELD_CLASS}
    >
      <option value="">Start from a template…</option>
      {departments.map(department => (
        <optgroup key={department} label={formatRoomName(department)}>
          {templates
            .filter(template => (template.department ?? "") === department)
            .map(({ id, person }) => (
              <option key={id} value={id} disabled={agents.some(agent => agent.id === id)}>
                {formatOccupantName({ id, department: null })}
                {person && `, ${person.name}`}
              </option>
            ))}
        </optgroup>
      ))}
    </select>
  );
};
