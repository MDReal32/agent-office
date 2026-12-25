import { AGENT_EFFORTS, type RosterAgent } from "@agent-office/api";

import { FIELD_CLASS, LABEL_CLASS } from "./const";
import { listModelChoices } from "./list-model-choices";

type AgentModels = Pick<RosterAgent, "model" | "backupModel" | "effort">;

interface AgentModelFieldsProps {
  models: AgentModels;
  saved: AgentModels | null;
  onChange: (models: Partial<AgentModels>) => void;
}

/**
 * The model an agent thinks with, the one it goes on with when that is unavailable or its limit is
 * reached, and how hard it thinks. Picking the backup as the model leaves the agent without a backup.
 */
export const AgentModelFields = ({ models, saved, onChange }: AgentModelFieldsProps) => {
  const { model, backupModel, effort } = models;
  const changeModel = (next: string | null) =>
    onChange({ model: next, backupModel: next === backupModel ? null : backupModel });

  return (
    <div className="grid grid-cols-3 items-end gap-2">
      <label className={LABEL_CLASS}>
        Model
        <select value={model ?? ""} onChange={event => changeModel(event.target.value || null)} className={FIELD_CLASS}>
          <option value="">The session's</option>
          {listModelChoices(model ?? saved?.model ?? null).map(choice => (
            <option key={choice} value={choice}>
              {choice}
            </option>
          ))}
        </select>
      </label>
      <label className={LABEL_CLASS}>
        Backup, when it's unavailable
        <select
          value={backupModel ?? ""}
          onChange={event => onChange({ backupModel: event.target.value || null })}
          className={FIELD_CLASS}
        >
          <option value="">None</option>
          {listModelChoices(backupModel ?? saved?.backupModel ?? null)
            .filter(choice => choice !== model)
            .map(choice => (
              <option key={choice} value={choice}>
                {choice}
              </option>
            ))}
        </select>
      </label>
      <label className={LABEL_CLASS}>
        Effort
        <select
          value={effort ?? ""}
          onChange={event => onChange({ effort: AGENT_EFFORTS.find(level => level === event.target.value) ?? null })}
          className={FIELD_CLASS}
        >
          <option value="">The model's own</option>
          {AGENT_EFFORTS.map(level => (
            <option key={level} value={level}>
              {level}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
};
