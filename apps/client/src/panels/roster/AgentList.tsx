import { HR_AGENT_ID, type RosterAgent } from "@agent-office/api";
import type { ReactNode } from "react";

import { BUTTON_CLASS } from "../form/const";

interface AgentListProps {
  agents: RosterAgent[];
  canEdit: boolean;
  prompt: ReactNode;
  templates: ReactNode;
  onAdd: () => void;
  onEdit: (agent: RosterAgent) => void;
  onRemove: (agent: RosterAgent) => void;
}

export const AgentList = ({ agents, canEdit, prompt, templates, onAdd, onEdit, onRemove }: AgentListProps) => (
  <section className="flex flex-col gap-2">
    <div className="flex items-center justify-between">
      <h3 className="text-xs font-medium text-neutral-500 uppercase">Agents</h3>
      <button type="button" onClick={onAdd} className={BUTTON_CLASS}>
        Add by hand
      </button>
    </div>
    {prompt}
    {templates}
    {agents.length === 0 && <p className="text-sm text-neutral-500">No agents yet.</p>}
    <ul className="flex flex-col gap-1">
      {agents.map(agent => (
        <li key={agent.id} className="flex items-center justify-between gap-2 rounded-lg bg-white/5 px-2 py-1.5">
          <div className="min-w-0">
            <p className="text-sm text-neutral-100">{agent.person?.name ?? agent.id}</p>
            <p className="truncate text-xs text-neutral-400">
              @{agent.id} · {agent.department ?? "no department"}
            </p>
          </div>
          {canEdit && (
            <div className="flex shrink-0 gap-1">
              <button type="button" onClick={() => onEdit(agent)} className={BUTTON_CLASS}>
                Edit
              </button>
              <button
                type="button"
                onClick={() => onRemove(agent)}
                disabled={agent.id === HR_AGENT_ID}
                title={
                  agent.id === HR_AGENT_ID ? "HR is built into the office: it can be changed, not removed" : undefined
                }
                className={`${BUTTON_CLASS} disabled:cursor-not-allowed disabled:opacity-40`}
              >
                Remove
              </button>
            </div>
          )}
        </li>
      ))}
    </ul>
  </section>
);
