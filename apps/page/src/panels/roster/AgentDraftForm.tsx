import { type AgentDraftRequest, ROSTER_ID_PATTERN, type RosterAgent, type RosterRoom } from "@agent-office/api";
import { useState } from "react";

import { formatRoomName } from "../../scene/format-room-name";
import { FIELD_CLASS, LABEL_CLASS } from "./const";
import { FormActions } from "./FormActions";
import { useFormSubmit } from "./use-form-submit";

interface AgentDraftFormProps {
  room: RosterRoom;
  onDraft: (request: AgentDraftRequest) => Promise<RosterAgent>;
  onDrafted: (draft: RosterAgent) => void;
  onCancel: () => void;
}

/**
 * Asks Claude to draft an agent for a room from a few words. The draft is not saved: it opens in the
 * agent form.
 */
export const AgentDraftForm = ({ room, onDraft, onDrafted, onCancel }: AgentDraftFormProps) => {
  const [department, setDepartment] = useState(room.departments[0] ?? "");
  const [brief, setBrief] = useState("");
  const { saving, error, submit } = useFormSubmit(async () =>
    onDrafted(await onDraft({ roomId: room.id, department, brief }))
  );
  const newDepartment = department !== "" && !room.departments.includes(department);

  return (
    <form onSubmit={submit} className="flex flex-col gap-3">
      <h3 className="text-sm font-medium text-neutral-100">
        New agent for {formatRoomName(room.id)}, drafted by Claude
      </h3>
      <label className={LABEL_CLASS}>
        Department
        <input
          value={department}
          onChange={event => setDepartment(event.target.value.trim())}
          list="roster-room-departments"
          required
          pattern={ROSTER_ID_PATTERN.source}
          placeholder="frontend"
          className={FIELD_CLASS}
        />
        <datalist id="roster-room-departments">
          {room.departments.map(name => (
            <option key={name} value={name} />
          ))}
        </datalist>
        {newDepartment && <span className="text-neutral-500">Added to this room when you save the agent.</span>}
      </label>
      <label className={LABEL_CLASS}>
        What should it do?
        <textarea
          value={brief}
          onChange={event => setBrief(event.target.value)}
          required
          rows={4}
          placeholder="Builds and fixes the page's React components, and writes their tests."
          className={FIELD_CLASS}
        />
      </label>
      <FormActions
        saving={saving}
        error={error}
        onCancel={onCancel}
        submitLabel="Draft with Claude"
        savingLabel="Claude is drafting…"
      />
    </form>
  );
};
