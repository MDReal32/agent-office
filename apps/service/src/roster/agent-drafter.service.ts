import type { AgentDraftAnswer } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { AGENT_ENVIRONMENT } from "../session/const";
import { OFFICE_CONFIG, WORKSPACE_ROOT } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { AgentFilesService } from "./agent-files.service";
import { AGENT_DRAFT_TIMEOUT_MS, RUN_DRAFT_QUERY } from "./const";
import { AgentNotFoundException } from "./exceptions/agent-not-found.exception";
import { OfficeRoomsService } from "./office-rooms.service";
import type { RunDraftQuery } from "./types/run-draft-query";
import type { UnfinishedDraftRequest } from "./types/unfinished-draft-request";
import { buildAgentDraftOptions } from "./utils/build-agent-draft-options";
import { buildAgentDraftPrompt } from "./utils/build-agent-draft-prompt";
import { readDraftResult } from "./utils/read-draft-result";
import { readProjectNotes } from "./utils/read-project-notes";

/**
 * Shapes an agent with Claude in a conversation with the superadmin: a new one from their own words, or
 * a saved one they want changed. The answer is only shown, never saved: the page holds it in the agent
 * form to be checked and saved. A department another room already holds keeps that room, and a saved
 * agent keeps its id.
 */
@Injectable()
export class AgentDrafterService {
  constructor(
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "coordinator">,
    @Inject(AGENT_ENVIRONMENT) private readonly environment: Record<string, string | undefined>,
    @Inject(RUN_DRAFT_QUERY) private readonly runDraftQuery: RunDraftQuery,
    private readonly agents: AgentFilesService,
    private readonly rooms: OfficeRoomsService
  ) {}

  async draft(request: UnfinishedDraftRequest) {
    const agents = this.agents.list();
    if (request.editing && !agents.some(({ id }) => id === request.editing)) {
      throw new AgentNotFoundException(request.editing);
    }

    const rooms = this.rooms.list();
    const prompt = buildAgentDraftPrompt({
      request,
      rooms,
      agents: agents.filter(({ id }) => id !== request.editing),
      coordinator: this.config.coordinator.agent,
      projectNotes: readProjectNotes(this.workspaceRoot)
    });
    const answer = await this.ask(prompt);

    const agent = request.editing ? { ...answer.agent, id: request.editing } : answer.agent;
    const holder = rooms.find(({ departments }) => agent.department !== null && departments.includes(agent.department));
    const roomId = agent.department === null ? null : (holder?.id ?? answer.roomId);
    return { reply: answer.reply, roomId, agent } satisfies AgentDraftAnswer;
  }

  private async ask(prompt: string) {
    const abortController = new AbortController();
    const timeout = setTimeout(() => abortController.abort(), AGENT_DRAFT_TIMEOUT_MS);
    try {
      const options = buildAgentDraftOptions(this.workspaceRoot, this.environment, abortController);
      return await readDraftResult(this.runDraftQuery({ prompt, options }));
    } finally {
      clearTimeout(timeout);
    }
  }
}
