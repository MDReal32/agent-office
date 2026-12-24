import {
  type AgentDraft,
  type AgentDraftAnswer,
  type AgentDraftMessage,
  type AgentDraftRequest,
  ROSTER_ID_MAX_LENGTH,
  ROSTER_ID_PATTERN,
  type RosterAgent,
  type RosterRoom
} from "@agent-office/api";
import { type ReactNode, useState } from "react";

import { AgentChat } from "./AgentChat";
import { AgentPlacementFields } from "./AgentPlacementFields";
import { DEFAULT_PERSON, FIELD_CLASS, LABEL_CLASS, ROSTER_ID_FORMAT } from "./const";
import { FormActions } from "./FormActions";
import { hasDraftChanged } from "./has-draft-changed";
import { hasPlacementChanged } from "./has-placement-changed";
import { listModelChoices } from "./list-model-choices";
import { PersonFields } from "./PersonFields";
import { splitList } from "./split-list";
import { useAgentDraftChat } from "./use-agent-draft-chat";
import { useFormSubmit } from "./use-form-submit";
import { useUnsavedWarning } from "./use-unsaved-warning";

interface AgentFormProps {
  existing: RosterAgent | null;
  openedRoomId: string | null;
  initial: AgentDraft;
  messages: AgentDraftMessage[];
  rooms: RosterRoom[];
  header: ReactNode;
  onAsk: (request: AgentDraftRequest) => Promise<AgentDraftAnswer>;
  onSave: (draft: AgentDraft) => Promise<void>;
  onCancel: () => void;
}

/**
 * An agent's fields beside the conversation in which Claude changes them: each answer of Claude's
 * replaces the fields, and anything typed in them goes to Claude with the next message.
 */
export const AgentForm = ({
  existing,
  openedRoomId,
  initial,
  messages,
  rooms,
  header,
  onAsk,
  onSave,
  onCancel
}: AgentFormProps) => {
  const [agent, setAgent] = useState(initial.agent);
  const [tools, setTools] = useState(initial.agent.tools.join(", "));
  const [roomId, setRoomId] = useState(initial.roomId ?? "");
  const edit = (changes: Partial<RosterAgent>) => setAgent(current => ({ ...current, ...changes }));
  const current = { roomId: roomId || null, agent: { ...agent, tools: splitList(tools) } } satisfies AgentDraft;

  const fill = (answer: AgentDraftAnswer) => {
    setAgent(answer.agent);
    setTools(answer.agent.tools.join(", "));
    setRoomId(answer.roomId ?? "");
  };
  const chat = useAgentDraftChat(messages, existing?.id ?? null, onAsk, fill);
  const { saving, error, submit } = useFormSubmit(() => onSave(current));
  useUnsavedWarning(hasDraftChanged(current, initial, existing));

  const place = (nextRoomId: string, department: string) => {
    setRoomId(nextRoomId);
    edit({ department: department || null });
  };

  return (
    <div className="flex h-[min(calc(100dvh-13rem),46rem)] flex-col sm:h-[min(80vh,46rem)] sm:flex-row">
      <AgentChat
        entries={chat.entries}
        asking={chat.asking}
        error={chat.error}
        onAsk={text => chat.ask(text, current)}
      />
      <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
        {header}
        <h3 className="text-sm font-medium text-neutral-100">{existing ? `Edit @${existing.id}` : "New agent"}</h3>
        <label className={LABEL_CLASS}>
          Agent id
          <input
            value={agent.id}
            onChange={event => edit({ id: event.target.value })}
            disabled={existing !== null}
            required
            pattern={ROSTER_ID_PATTERN.source}
            title={ROSTER_ID_FORMAT}
            maxLength={ROSTER_ID_MAX_LENGTH}
            placeholder="frontend-programmer"
            className={`${FIELD_CLASS} disabled:opacity-60`}
          />
        </label>
        <label className={LABEL_CLASS}>
          What it does, for Claude Code to know when to call it
          <input
            value={agent.description}
            onChange={event => edit({ description: event.target.value })}
            required
            className={FIELD_CLASS}
          />
        </label>
        <AgentPlacementFields
          rooms={rooms}
          roomId={roomId}
          department={agent.department ?? ""}
          moved={hasPlacementChanged(current, existing, openedRoomId)}
          onChange={place}
        />
        <div className="grid grid-cols-2 gap-2">
          <label className={LABEL_CLASS}>
            Model
            <select
              value={agent.model ?? ""}
              onChange={event => edit({ model: event.target.value || null })}
              className={FIELD_CLASS}
            >
              <option value="">The session's</option>
              {listModelChoices(agent.model ?? existing?.model ?? null).map(model => (
                <option key={model} value={model}>
                  {model}
                </option>
              ))}
            </select>
          </label>
          <label className={LABEL_CLASS}>
            Tools; empty for every tool
            <input
              value={tools}
              onChange={event => setTools(event.target.value)}
              placeholder="Read, Grep, Glob"
              className={FIELD_CLASS}
            />
          </label>
        </div>
        <label className="flex items-center gap-2 text-xs text-neutral-300">
          <input
            type="checkbox"
            checked={agent.person !== null}
            onChange={event => edit({ person: event.target.checked ? DEFAULT_PERSON : null })}
          />
          Drawn as a person
        </label>
        {agent.person && <PersonFields person={agent.person} onChange={person => edit({ person })} />}
        <label className={LABEL_CLASS}>
          Instructions
          <textarea
            value={agent.instructions}
            onChange={event => edit({ instructions: event.target.value })}
            rows={10}
            placeholder="You are the office's frontend programmer…"
            className={`${FIELD_CLASS} font-mono text-xs`}
          />
        </label>
        <FormActions
          saving={saving}
          error={error}
          onCancel={onCancel}
          submitLabel={existing ? "Save" : "Hire"}
          savingLabel={existing ? "Saving…" : "HR is opening the pull request…"}
        />
      </form>
    </div>
  );
};
