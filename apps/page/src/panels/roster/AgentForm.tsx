import { AGENT_MODELS, ROSTER_ID_PATTERN, type RosterAgent } from "@agent-office/api";
import { useState } from "react";

import { DEFAULT_PERSON, FIELD_CLASS, LABEL_CLASS, NEW_AGENT } from "./const";
import { FormActions } from "./FormActions";
import { PersonFields } from "./PersonFields";
import { splitList } from "./split-list";
import { useFormSubmit } from "./use-form-submit";

interface AgentFormProps {
  agent: RosterAgent | null;
  draft?: RosterAgent;
  departments: string[];
  onSave: (agent: RosterAgent) => Promise<void>;
  onCancel: () => void;
}

export const AgentForm = ({ agent, draft: claudeDraft, departments, onSave, onCancel }: AgentFormProps) => {
  const [draft, setDraft] = useState(agent ?? claudeDraft ?? NEW_AGENT);
  const [tools, setTools] = useState(draft.tools.join(", "));
  const { saving, error, submit } = useFormSubmit(() => onSave({ ...draft, tools: splitList(tools) }));
  const edit = (changes: Partial<RosterAgent>) => setDraft(current => ({ ...current, ...changes }));

  return (
    <form onSubmit={submit} className="flex flex-col gap-3">
      <h3 className="text-sm font-medium text-neutral-100">{agent ? `Edit @${agent.id}` : "New agent"}</h3>
      {claudeDraft && (
        <p className="text-xs text-sky-300">Claude's draft. Check it and change anything, then save it.</p>
      )}
      <label className={LABEL_CLASS}>
        Agent id
        <input
          value={draft.id}
          onChange={event => edit({ id: event.target.value })}
          disabled={agent !== null}
          required
          pattern={ROSTER_ID_PATTERN.source}
          placeholder="frontend-programmer"
          className={`${FIELD_CLASS} disabled:opacity-60`}
        />
      </label>
      <label className={LABEL_CLASS}>
        What it does, for Claude Code to know when to call it
        <input
          value={draft.description}
          onChange={event => edit({ description: event.target.value })}
          required
          className={FIELD_CLASS}
        />
      </label>
      <div className="grid grid-cols-2 gap-2">
        <label className={LABEL_CLASS}>
          Department
          <input
            value={draft.department ?? ""}
            onChange={event => edit({ department: event.target.value.trim() || null })}
            list="roster-departments"
            pattern={ROSTER_ID_PATTERN.source}
            placeholder="none: the lobby"
            className={FIELD_CLASS}
          />
          <datalist id="roster-departments">
            {departments.map(department => (
              <option key={department} value={department} />
            ))}
          </datalist>
        </label>
        <label className={LABEL_CLASS}>
          Model
          <select
            value={draft.model ?? ""}
            onChange={event => edit({ model: event.target.value || null })}
            className={FIELD_CLASS}
          >
            <option value="">The session's</option>
            {AGENT_MODELS.map(model => (
              <option key={model} value={model}>
                {model}
              </option>
            ))}
          </select>
        </label>
      </div>
      <label className={LABEL_CLASS}>
        Tools, separated by commas; empty for every tool
        <input
          value={tools}
          onChange={event => setTools(event.target.value)}
          placeholder="Read, Grep, Glob"
          className={FIELD_CLASS}
        />
      </label>
      <label className="flex items-center gap-2 text-xs text-neutral-300">
        <input
          type="checkbox"
          checked={draft.person !== null}
          onChange={event => edit({ person: event.target.checked ? DEFAULT_PERSON : null })}
        />
        Drawn as a person
      </label>
      {draft.person && <PersonFields person={draft.person} onChange={person => edit({ person })} />}
      <label className={LABEL_CLASS}>
        Instructions
        <textarea
          value={draft.instructions}
          onChange={event => edit({ instructions: event.target.value })}
          rows={8}
          placeholder="You are the office's frontend programmer…"
          className={`${FIELD_CLASS} font-mono`}
        />
      </label>
      <FormActions saving={saving} error={error} onCancel={onCancel} />
    </form>
  );
};
