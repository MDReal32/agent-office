import type { AgentDraftRequest, RosterAgent } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { AGENT_ENVIRONMENT } from "../session/const";
import { OFFICE_CONFIG, WORKSPACE_ROOT } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { AgentFilesService } from "./agent-files.service";
import { AGENT_DRAFT_TIMEOUT_MS, RUN_DRAFT_QUERY } from "./const";
import { RoomNotFoundException } from "./exceptions/room-not-found.exception";
import { OfficeRoomsService } from "./office-rooms.service";
import type { RunDraftQuery } from "./types/run-draft-query";
import { buildAgentDraftOptions } from "./utils/build-agent-draft-options";
import { buildAgentDraftPrompt } from "./utils/build-agent-draft-prompt";
import { readDraftResult } from "./utils/read-draft-result";
import { readProjectNotes } from "./utils/read-project-notes";

/**
 * Asks Claude to draft a new agent for a room from the superadmin's own words. The draft is only
 * answered, never saved: the page opens it in the agent form to be checked and saved.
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

  async draft(request: AgentDraftRequest) {
    const room = this.rooms.list().find(({ id }) => id === request.roomId);
    if (!room) {
      throw new RoomNotFoundException(request.roomId);
    }

    const prompt = buildAgentDraftPrompt({
      request,
      room,
      agents: this.agents.list(),
      coordinator: this.config.coordinator.agent,
      projectNotes: readProjectNotes(this.workspaceRoot)
    });
    const abortController = new AbortController();
    const timeout = setTimeout(() => abortController.abort(), AGENT_DRAFT_TIMEOUT_MS);
    try {
      const options = buildAgentDraftOptions(this.workspaceRoot, this.environment, abortController);
      const drafted = await readDraftResult(this.runDraftQuery({ prompt, options }));
      return { ...drafted, department: request.department } satisfies RosterAgent;
    } finally {
      clearTimeout(timeout);
    }
  }
}
