import type { AgentDraftContext } from "../types/agent-draft-context";
import { describeDraftMessage } from "./describe-draft-message";
import { describeOfficeAgent } from "./describe-office-agent";
import { describeOfficeRoom } from "./describe-office-room";

export const buildAgentDraftPrompt = ({ request, rooms, agents, coordinator, projectNotes }: AgentDraftContext) =>
  [
    rooms.length > 0
      ? `The office's rooms and their departments:\n${rooms.map(describeOfficeRoom).join("\n")}`
      : "The office has no rooms yet.",
    `The office's coordinator is ${coordinator}, which hands agents their work.`,
    agents.length > 0
      ? `The office's other agents:\n${agents.map(describeOfficeAgent).join("\n")}`
      : "The office has no other agents yet.",
    projectNotes ? `The workspace's CLAUDE.md:\n<workspace-notes>\n${projectNotes}\n</workspace-notes>` : null,
    request.editing ? `The founder is changing the saved agent ${request.editing}, whose id stays.` : null,
    request.current ? `The agent as it stands now:\n${JSON.stringify(request.current, null, 2)}` : null,
    `The conversation so far:\n${request.messages.map(describeDraftMessage).join("\n")}`
  ]
    .filter(part => part !== null)
    .join("\n\n");
