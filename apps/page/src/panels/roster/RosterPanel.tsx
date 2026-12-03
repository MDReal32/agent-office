import type { RosterAgent, RosterRoom } from "@agent-office/api";
import { useState } from "react";

import { describeError } from "../../connection/describe-error";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { AgentDraftForm } from "./AgentDraftForm";
import { AgentForm } from "./AgentForm";
import { AgentList } from "./AgentList";
import { listDepartments } from "./list-departments";
import { RoomForm } from "./RoomForm";
import { RoomList } from "./RoomList";
import type { RosterEditing } from "./types/roster-editing";
import { useRoster } from "./use-roster";

interface RosterPanelProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
}

/**
 * Where the superadmin adds, changes and removes the office's rooms and agents. Each change is written
 * to the workspace and shows on the floor plan at once. Closing it only hides it, so a form left open
 * keeps what was typed until it is saved or cancelled.
 */
export const RosterPanel = ({ keeper, open }: RosterPanelProps) => {
  const { roster, loadError, change, draftAgent } = useRoster(keeper, open);
  const [editing, setEditing] = useState<RosterEditing | null>(null);
  const [removeError, setRemoveError] = useState<string | null>(null);

  const saveRoom = async (room: RosterRoom) => {
    const existing = editing?.kind === "room" ? editing.room : null;
    await (existing ? change(`/rooms/${existing.id}`, "PUT", room) : change("/rooms", "POST", room));
    setEditing(null);
  };

  const saveAgent = async ({ id, ...changes }: RosterAgent) => {
    const existing = editing?.kind === "agent" ? editing.agent : null;
    await (existing ? change(`/agents/${id}`, "PUT", changes) : change("/agents", "POST", { id, ...changes }));
    setEditing(null);
  };

  const saveDraftedAgent = async (room: RosterRoom, agent: RosterAgent) => {
    const current = roster?.rooms.find(({ id }) => id === room.id) ?? room;
    const department = agent.department;
    if (department && !listDepartments(roster?.rooms ?? []).includes(department)) {
      await change(`/rooms/${current.id}`, "PUT", { ...current, departments: [...current.departments, department] });
    }
    await change("/agents", "POST", agent);
    setEditing(null);
  };

  const remove = (path: string, name: string) => {
    if (!window.confirm(`Remove ${name}? Its file or entry is deleted from the workspace.`)) {
      return;
    }
    setRemoveError(null);
    change(path, "DELETE").catch(error => setRemoveError(describeError(error)));
  };

  return (
    <div className="flex max-h-[80vh] flex-col gap-4 overflow-y-auto p-4">
      <div className="pr-8">
        <h2 className="font-semibold text-neutral-100">Rooms and agents</h2>
        <p className="text-xs text-neutral-400">Saved to the workspace, shown on the floor plan at once.</p>
      </div>
      {loadError && <p className="text-sm text-red-400">{loadError}</p>}
      {removeError && <p className="text-sm text-red-400">{removeError}</p>}
      {!roster && !loadError && <p className="text-sm text-neutral-400">Reading the workspace…</p>}
      {roster && editing?.kind === "room" && (
        <RoomForm room={editing.room} onSave={saveRoom} onCancel={() => setEditing(null)} />
      )}
      {roster && editing?.kind === "drafting" && (
        <AgentDraftForm
          room={editing.room}
          onDraft={draftAgent}
          onDrafted={draft => setEditing({ kind: "drafted", room: editing.room, draft })}
          onCancel={() => setEditing(null)}
        />
      )}
      {roster && editing?.kind === "drafted" && (
        <AgentForm
          agent={null}
          draft={editing.draft}
          departments={listDepartments(roster.rooms)}
          onSave={agent => saveDraftedAgent(editing.room, agent)}
          onCancel={() => setEditing(null)}
        />
      )}
      {roster && editing?.kind === "agent" && (
        <AgentForm
          agent={editing.agent}
          departments={listDepartments(roster.rooms)}
          onSave={saveAgent}
          onCancel={() => setEditing(null)}
        />
      )}
      {roster && !editing && (
        <>
          <RoomList
            rooms={roster.rooms}
            onAdd={() => setEditing({ kind: "room", room: null })}
            onDraftAgent={room => setEditing({ kind: "drafting", room })}
            onEdit={room => setEditing({ kind: "room", room })}
            onRemove={room => remove(`/rooms/${room.id}`, `the ${room.id} room`)}
          />
          <AgentList
            agents={roster.agents}
            onAdd={() => setEditing({ kind: "agent", agent: null })}
            onEdit={agent => setEditing({ kind: "agent", agent })}
            onRemove={agent => remove(`/agents/${agent.id}`, `@${agent.id}`)}
          />
        </>
      )}
    </div>
  );
};
