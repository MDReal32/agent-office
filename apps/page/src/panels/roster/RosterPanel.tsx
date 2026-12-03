import { AGENT_DRAFT_AUTHOR, type AgentProposal, type RosterAgent, type RosterRoom } from "@agent-office/api";
import { useEffect, useRef, useState } from "react";

import { describeError } from "../../connection/describe-error";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { AgentForm } from "./AgentForm";
import { AgentList } from "./AgentList";
import { AgentPrompt } from "./AgentPrompt";
import { NEW_AGENT } from "./const";
import { RoomForm } from "./RoomForm";
import { RoomList } from "./RoomList";
import { RosterHeader } from "./RosterHeader";
import { saveAgentDraft } from "./save-agent-draft";
import { toAgentDraft } from "./to-agent-draft";
import type { RosterEditing } from "./types/roster-editing";
import { useRoster } from "./use-roster";

interface RosterPanelProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  proposal: AgentProposal | null;
  proposerName: string | null;
  onWideChange: (wide: boolean) => void;
}

/**
 * Where the superadmin adds, changes and removes the office's rooms and agents. Each change is written
 * to the workspace and shows on the floor plan at once. Closing it only hides it, so a form left open
 * keeps what was typed until it is saved or cancelled. An agent's form widens the card for Claude's
 * chat beside it. An agent another agent proposes, such as HR's, opens in that form once, with the
 * proposer's note.
 */
export const RosterPanel = ({ keeper, open, proposal, proposerName, onWideChange }: RosterPanelProps) => {
  const { roster, loadError, change, draftAgent } = useRoster(keeper, open);
  const [editing, setEditing] = useState<RosterEditing | null>(null);
  const [removeError, setRemoveError] = useState<string | null>(null);

  const openedProposal = useRef<string | null>(null);

  useEffect(() => {
    onWideChange(editing?.kind === "agent");
  }, [editing, onWideChange]);

  useEffect(() => {
    if (!proposal || !roster || openedProposal.current === proposal.id) {
      return;
    }
    openedProposal.current = proposal.id;
    const proposer = proposerName ?? proposal.proposedBy;
    setEditing({
      kind: "agent",
      existing: roster.agents.find(({ id }) => id === proposal.existing) ?? null,
      draft: proposal.draft,
      messages: [
        {
          author: AGENT_DRAFT_AUTHOR.claude,
          text: `${proposer} proposed this agent${proposal.note ? `: ${proposal.note}` : "."} Check it, ask me for changes, then save it.`
        }
      ]
    });
  }, [proposal, proposerName, roster]);

  const saveRoom = async (room: RosterRoom) => {
    const existing = editing?.kind === "room" ? editing.room : null;
    await (existing ? change(`/rooms/${existing.id}`, "PUT", room) : change("/rooms", "POST", room));
    setEditing(null);
  };

  const editAgent = (agent: RosterAgent | null) =>
    setEditing({
      kind: "agent",
      existing: agent,
      draft: agent ? toAgentDraft(agent, roster?.rooms ?? []) : { roomId: null, agent: NEW_AGENT },
      messages: []
    });

  const remove = (path: string, name: string) => {
    if (!window.confirm(`Remove ${name}? Its file or entry is deleted from the workspace.`)) {
      return;
    }
    setRemoveError(null);
    change(path, "DELETE").catch(error => setRemoveError(describeError(error)));
  };

  if (roster && editing?.kind === "agent") {
    return (
      <AgentForm
        existing={editing.existing}
        initial={editing.draft}
        messages={editing.messages}
        rooms={roster.rooms}
        header={<RosterHeader />}
        onAsk={draftAgent}
        onSave={async draft => {
          await saveAgentDraft({ draft, existing: editing.existing, rooms: roster.rooms, change });
          setEditing(null);
        }}
        onCancel={() => setEditing(null)}
      />
    );
  }

  return (
    <div className="flex max-h-[80vh] flex-col gap-4 overflow-y-auto p-4">
      <RosterHeader />
      {loadError && <p className="text-sm text-red-400">{loadError}</p>}
      {removeError && <p className="text-sm text-red-400">{removeError}</p>}
      {!roster && !loadError && <p className="text-sm text-neutral-400">Reading the workspace…</p>}
      {roster && editing?.kind === "room" && (
        <RoomForm room={editing.room} onSave={saveRoom} onCancel={() => setEditing(null)} />
      )}
      {roster && !editing && (
        <>
          <RoomList
            rooms={roster.rooms}
            onAdd={() => setEditing({ kind: "room", room: null })}
            onEdit={room => setEditing({ kind: "room", room })}
            onRemove={room => remove(`/rooms/${room.id}`, `the ${room.id} room`)}
          />
          <AgentList
            agents={roster.agents}
            prompt={
              <AgentPrompt
                onAsk={draftAgent}
                onDrafted={(draft, messages) => setEditing({ kind: "agent", existing: null, draft, messages })}
              />
            }
            onAdd={() => editAgent(null)}
            onEdit={editAgent}
            onRemove={agent => remove(`/agents/${agent.id}`, `@${agent.id}`)}
          />
        </>
      )}
    </div>
  );
};
