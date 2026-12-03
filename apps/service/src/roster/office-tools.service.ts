import { randomUUID } from "node:crypto";

import { OFFICE_EVENT } from "@agent-office/api";
import { createSdkMcpServer, tool } from "@anthropic-ai/claude-agent-sdk";
import { Injectable } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { AgentFilesService } from "./agent-files.service";
import { OFFICE_TOOLS_SERVER, PROPOSE_AGENT_DESCRIPTION, PROPOSE_AGENT_TOOL } from "./const";
import { OfficeRoomsService } from "./office-rooms.service";
import { agentProposalInputShape } from "./schema/agent-proposal-input.schema";
import type { AgentProposalInput } from "./types/agent-proposal-input";
import { buildAgentProposal } from "./utils/build-agent-proposal";

/**
 * The tools the office gives its agents' sessions, as an in-process MCP server. Each session gets a
 * server of its own, since an MCP server serves one connection. `propose_agent` saves nothing: it
 * opens the agent in the superadmin's editor on the page.
 */
@Injectable()
export class OfficeToolsService {
  constructor(
    private readonly events: OfficeEventBus,
    private readonly agents: AgentFilesService,
    private readonly rooms: OfficeRoomsService
  ) {}

  createServer(proposedBy: string) {
    return createSdkMcpServer({
      name: OFFICE_TOOLS_SERVER,
      tools: [
        tool(PROPOSE_AGENT_TOOL, PROPOSE_AGENT_DESCRIPTION, agentProposalInputShape, input =>
          Promise.resolve(this.propose(proposedBy, input))
        )
      ]
    });
  }

  private propose(proposedBy: string, input: AgentProposalInput) {
    if (input.changing && !this.agents.list().some(({ id }) => id === input.changing)) {
      return {
        isError: true,
        content: [{ type: "text" as const, text: `The office has no agent called ${input.changing} to change.` }]
      };
    }

    const proposal = buildAgentProposal({ id: randomUUID(), proposedBy, input, rooms: this.rooms.list() });
    this.events.publish({ type: OFFICE_EVENT.agentProposed, proposal });
    return {
      content: [
        {
          type: "text" as const,
          text: "The agent is open in the founders' Rooms and agents editor, filled in. Nothing is saved until a founder checks and saves it, so tell them it is waiting there."
        }
      ]
    };
  }
}
