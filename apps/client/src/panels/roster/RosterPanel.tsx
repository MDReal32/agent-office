import type { AgentProposal, Room, RoomEdit, RosterAgent, RosterRoom } from "@agent-office/api";
import { useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { DOCK_SCROLL_CLASS } from "../dock/const";
import { useUnsavedWarning } from "../form/use-unsaved-warning";
import { AgentForm } from "./AgentForm";
import { AgentList } from "./AgentList";
import { AgentPrompt } from "./AgentPrompt";
import { AgentTemplates } from "./AgentTemplates";
import { NEW_AGENT } from "./const";
import { findRoomOfAgent } from "./find-room-of-agent";
import { toProposalEditing } from "./proposals/to-proposal-editing";
import { RoomForm } from "./RoomForm";
import { RoomList } from "./RoomList";
import { RosterHeader } from "./RosterHeader";
import { saveAgentDraft } from "./save-agent-draft";
import { toTemplateDraft } from "./to-template-draft";
import type { AgentEditing } from "./types/agent-editing";
import type { RosterEditing } from "./types/roster-editing";
import { useRoster } from "./use-roster";

interface RosterPanelProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  plannedRooms: Room[] | null;
  proposal: AgentProposal | null;
  proposerName: string | null;
  onProposalFinished: (proposalId: string) => void;
  onWideChange: (wide: boolean) => void;
}

/**
 * The office's rooms and agents. Anyone hires a new agent here; only the superadmin changes or removes
 * one and edits rooms, which is written to the workspace and shows on the floor plan at once. Closing it only hides it, so a form left open
 * keeps what was typed until it is saved or cancelled. An agent's form widens the card for Claude's
 * chat beside it. An agent another agent proposes, such as HR's, opens in that form with the proposer's
 * note. A form is never replaced: a proposal, `proposal` being the first one waiting, and an agent Claude
 * has just drafted both wait until the open form is saved or cancelled.
 */
export const RosterPanel = ({
  keeper,
  open,
  plannedRooms,
  proposal,
  proposerName,
  onProposalFinished,
  onWideChange
}: RosterPanelProps) => {
  const { roster, loadError, change, draftAgent } = useRoster(keeper, open, plannedRooms);
  const [editing, setEditing] = useState<RosterEditing | null>(null);
  const [promptText, setPromptText] = useState("");
  useUnsavedWarning(promptText.trim() !== "");
  const [drafting, setDrafting] = useState(false);
  const [drafted, setDrafted] = useState<AgentEditing | null>(null);
  const [removeError, setRemoveError] = useState<string | null>(null);

  useEffect(() => {
    onWideChange(editing?.kind === "agent");
  }, [editing, onWideChange]);

  useEffect(() => {
    if (!roster || editing || drafting) {
      return;
    }
    if (drafted) {
      setEditing(drafted);
      setDrafted(null);
      return;
    }
    if (proposal) {
      setEditing(toProposalEditing(proposal, proposerName, roster));
    }
  }, [proposal, proposerName, roster, editing, drafting, drafted]);

  const closeForm = () => {
    if (editing?.kind === "agent" && editing.proposalId) {
      onProposalFinished(editing.proposalId);
    }
    setEditing(null);
  };

  const saveRoom = async (room: RosterRoom) => {
    const existing = editing?.kind === "room" ? editing.room : null;
    await (existing
      ? change(`/rooms/${existing.id}`, "PUT", { room, replaces: existing } satisfies RoomEdit)
      : change("/rooms", "POST", room));
    closeForm();
  };

  const editAgent = (agent: RosterAgent | null) => {
    const roomId = agent && findRoomOfAgent(agent, roster?.rooms ?? []);
    setEditing({
      kind: "agent",
      proposalId: null,
      existing: agent,
      template: null,
      openedRoomId: roomId,
      draft: { roomId, agent: agent ?? NEW_AGENT },
      messages: []
    });
  };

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
        template={editing.template}
        openedRoomId={editing.openedRoomId}
        initial={editing.draft}
        messages={editing.messages}
        rooms={roster.rooms}
        header={<RosterHeader canEdit={keeper.superadmin} />}
        onAsk={draftAgent}
        onSave={async draft => {
          await saveAgentDraft({ draft, existing: editing.existing, openedRoomId: editing.openedRoomId, change });
          closeForm();
        }}
        onCancel={closeForm}
      />
    );
  }

  return (
    <div className={DOCK_SCROLL_CLASS}>
      <RosterHeader
        key={`${editing?.kind} ${roster?.rooms.length} ${roster?.agents.length}`}
        canEdit={keeper.superadmin}
      />
      {loadError && <p className="wrap-anywhere text-red-400 text-sm">{loadError}</p>}
      {removeError && <p className="wrap-anywhere text-red-400 text-sm">{removeError}</p>}
      {!roster && !loadError && <p className="text-sm text-neutral-400">Reading the workspace…</p>}
      {roster && editing?.kind === "room" && <RoomForm room={editing.room} onSave={saveRoom} onCancel={closeForm} />}
      {roster && !editing && (
        <>
          <RoomList
            rooms={roster.rooms}
            canEdit={keeper.superadmin}
            onAdd={() => setEditing({ kind: "room", room: null })}
            onEdit={room => setEditing({ kind: "room", room })}
            onRemove={room => remove(`/rooms/${room.id}`, `the ${room.id} room`)}
          />
          <AgentList
            agents={roster.agents}
            coordinator={roster.coordinator}
            canEdit={keeper.superadmin}
            prompt={
              <AgentPrompt
                text={promptText}
                onTextChange={setPromptText}
                asking={drafting}
                onAskingChange={setDrafting}
                onAsk={draftAgent}
                onDrafted={(draft, messages) =>
                  setDrafted({
                    kind: "agent",
                    proposalId: null,
                    existing: null,
                    template: null,
                    openedRoomId: null,
                    draft,
                    messages
                  })
                }
              />
            }
            templates={
              <AgentTemplates
                keeper={keeper}
                agents={roster.agents}
                onPick={template =>
                  setEditing({
                    kind: "agent",
                    proposalId: null,
                    existing: null,
                    template,
                    openedRoomId: null,
                    draft: toTemplateDraft(template, roster.rooms),
                    messages: []
                  })
                }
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
