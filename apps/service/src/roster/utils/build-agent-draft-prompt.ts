import type { AgentDraftContext } from "../types/agent-draft-context";
import { describeOfficeAgent } from "./describe-office-agent";

export const buildAgentDraftPrompt = ({ request, room, agents, coordinator, projectNotes }: AgentDraftContext) =>
  [
    `Draft a new agent for the ${room.id} room, in its ${request.department} department.`,
    `What the founder wants it to do:\n${request.brief}`,
    `Departments in the ${room.id} room: ${room.departments.length > 0 ? room.departments.join(", ") : "none yet"}.`,
    `The office's coordinator is ${coordinator}, which hands agents their work.`,
    agents.length > 0
      ? `Agents the office already has:\n${agents.map(describeOfficeAgent).join("\n")}`
      : "The office has no other agents yet.",
    projectNotes ? `The workspace's CLAUDE.md:\n<workspace-notes>\n${projectNotes}\n</workspace-notes>` : null
  ]
    .filter(part => part !== null)
    .join("\n\n");
