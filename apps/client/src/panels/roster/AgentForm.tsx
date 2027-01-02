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

import { DOCK_FORM_HEIGHT_CLASS } from "../dock/const";
import { confirmDiscard } from "../form/confirm-discard";
import { FIELD_CLASS, LABEL_CLASS } from "../form/const";
import { FormActions } from "../form/FormActions";
import { useFormSubmit } from "../form/use-form-submit";
import { useUnsavedWarning } from "../form/use-unsaved-warning";
import { AgentChat } from "./AgentChat";
import { AgentModelFields } from "./AgentModelFields";
import { AgentPlacementFields } from "./AgentPlacementFields";
import { DEFAULT_PERSON, ROSTER_ID_FORMAT } from "./const";
import { hasDraftChanged } from "./has-draft-changed";
import { hasPlacementChanged } from "./has-placement-changed";
import { PersonFields } from "./PersonFields";
import { splitList } from "./split-list";
import { useAgentDraftChat } from "./use-agent-draft-chat";

interface AgentFormProps {
  existing: RosterAgent | null;
  template: RosterAgent | null;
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
  template,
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
  const [request, setRequest] = useState("");
  const edit = (changes: Partial<RosterAgent>) => setAgent(current => ({ ...current, ...changes }));
  const current = { roomId: roomId || null, agent: { ...agent, tools: splitList(tools) } } satisfies AgentDraft;

  const fill = (answer: AgentDraftAnswer) => {
    setAgent(answer.agent);
    setTools(answer.agent.tools.join(", "));
    setRoomId(answer.roomId ?? "");
  };
  const chat = useAgentDraftChat(messages, existing?.id ?? null, onAsk, fill);
  const { saving, error, submit } = useFormSubmit(() => onSave(current));
  const unsaved = hasDraftChanged(current, initial, existing ?? template) || request.trim() !== "";
  useUnsavedWarning(unsaved);

  const cancel = () => {
    if (confirmDiscard(unsaved)) {
      onCancel();
    }
  };

  const place = (nextRoomId: string, department: string) => {
    setRoomId(nextRoomId);
    edit({ department: department || null });
  };

  return (
    <div className={`${DOCK_FORM_HEIGHT_CLASS} flex flex-col beside:flex-row`}>
      <AgentChat
        text={request}
        onTextChange={setRequest}
        entries={chat.entries}
        asking={chat.asking}
        error={chat.error}
        onAsk={text => chat.ask(text, current)}
      />
      <form onSubmit={submit} className="flex flex-col gap-3 p-4 beside:min-h-0 beside:flex-1 beside:overflow-y-auto">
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
        <AgentModelFields models={agent} saved={existing} onChange={edit} />
        <label className={LABEL_CLASS}>
          Tools; empty for every tool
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
            checked={agent.person !== null}
            onChange={event => edit({ person: event.target.checked ? (initial.agent.person ?? DEFAULT_PERSON) : null })}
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
          onCancel={cancel}
          submitLabel={existing ? "Save" : "Hire"}
          savingLabel={existing ? "Saving…" : "HR is opening the pull request…"}
        />
      </form>
    </div>
  );
};
