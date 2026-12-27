import type { RosterAgent } from "@agent-office/api";
import type { ReactNode } from "react";

import { BUTTON_CLASS } from "../form/const";
import { isSystemAgent } from "./is-system-agent";
import { SystemAgentTag } from "./SystemAgentTag";

interface AgentListProps {
  agents: RosterAgent[];
  coordinator: string;
  canEdit: boolean;
  prompt: ReactNode;
  templates: ReactNode;
  onAdd: () => void;
  onEdit: (agent: RosterAgent) => void;
  onRemove: (agent: RosterAgent) => void;
}

export const AgentList = ({
  agents,
  coordinator,
  canEdit,
  prompt,
  templates,
  onAdd,
  onEdit,
  onRemove
}: AgentListProps) => (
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
            <p className="flex items-center gap-1.5 text-sm text-neutral-100">
              <span className="truncate">{agent.person?.name ?? agent.id}</span>
              {isSystemAgent(agent.id, coordinator) && <SystemAgentTag />}
            </p>
            <p className="truncate text-xs text-neutral-400">
              @{agent.id} · {agent.department ?? "no department"}
            </p>
          </div>
          {canEdit && (
            <div className="flex shrink-0 gap-1">
              <button type="button" onClick={() => onEdit(agent)} className={BUTTON_CLASS}>
                Edit
              </button>
              {!isSystemAgent(agent.id, coordinator) && (
                <button type="button" onClick={() => onRemove(agent)} className={BUTTON_CLASS}>
                  Remove
                </button>
              )}
            </div>
          )}
        </li>
      ))}
    </ul>
  </section>
);
