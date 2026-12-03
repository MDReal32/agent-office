import { existsSync } from "node:fs";
import { join } from "node:path";

import { type AgentDraft, OFFICE_EVENT } from "@agent-office/api";
import { Inject, Injectable, Logger, type OnApplicationShutdown, type OnModuleInit } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { AGENT_FILE_EXTENSION } from "../floor-plan/const";
import { FloorPlanLoaderService } from "../floor-plan/floor-plan-loader.service";
import { AgentFilesService } from "../roster/agent-files.service";
import { OfficeRoomsService } from "../roster/office-rooms.service";
import { formatAgentFile } from "../roster/utils/format-agent-file";
import { OFFICE_CONFIG, WORKSPACE_ROOT } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { HIRE_CHECK_INTERVAL_MS, HR_AGENT_ID, PULL_REQUEST_STATE, RUN_PROGRAM } from "./const";
import { HirePendingException } from "./exceptions/hire-pending.exception";
import { HireDescriberService } from "./hire-describer.service";
import { HirePullRequestService } from "./hire-pull-request.service";
import { HireStoreService } from "./hire-store.service";
import type { Hire } from "./types/hire";
import type { RunProgram } from "./types/run-program";
import { planHireRoom } from "./utils/plan-hire-room";

/**
 * Hires a new agent the founders saved: HR writes the words, the office opens the pull request that
 * adds the agent's file and its room, and HR announces it in her chat. Saving is the founders'
 * approval, so nothing more is asked. The agent waits on the floor plan until its file is in the
 * workspace, and leaves it if the pull request is closed unmerged.
 */
@Injectable()
export class HiringService implements OnModuleInit, OnApplicationShutdown {
  private readonly logger = new Logger(HiringService.name);
  private interval: NodeJS.Timeout | null = null;

  constructor(
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "agents">,
    @Inject(RUN_PROGRAM) private readonly run: RunProgram,
    private readonly agents: AgentFilesService,
    private readonly rooms: OfficeRoomsService,
    private readonly store: HireStoreService,
    private readonly describer: HireDescriberService,
    private readonly pullRequests: HirePullRequestService,
    private readonly floorPlanLoader: FloorPlanLoaderService,
    private readonly events: OfficeEventBus
  ) {}

  onModuleInit() {
    this.interval = setInterval(() => this.checkInBackground(), HIRE_CHECK_INTERVAL_MS);
  }

  onApplicationShutdown() {
    if (this.interval) {
      clearInterval(this.interval);
    }
  }

  async hire({ roomId, agent }: AgentDraft) {
    this.agents.checkNewId(agent.id);
    const pending = this.store.list().find(hire => hire.agent.id === agent.id);
    if (pending) {
      throw new HirePendingException(agent.id, pending.pullRequest.url);
    }

    const room = planHireRoom(this.rooms.list(), roomId, agent.department);
    const change = {
      agentPath: join(this.config.agents, `${agent.id}${AGENT_FILE_EXTENSION}`),
      agentFile: formatAgentFile(agent),
      room
    };
    const baseBranch = await this.pullRequests.readBaseBranch();
    const description = await this.describer.describe({ change, baseBranch });
    const pullRequest = await this.pullRequests.open(change, baseBranch, description);

    this.store.add({ agent, room, pullRequest });
    this.floorPlanLoader.reload();
    this.events.publish({
      type: OFFICE_EVENT.chatMessage,
      actorId: HR_AGENT_ID,
      text: `${description.announcement}\n\n${pullRequest.url}`,
      conversationId: HR_AGENT_ID
    });

    return pullRequest;
  }

  private checkInBackground() {
    this.checkHires().catch(error => this.logger.warn(`Checking the hires' pull requests failed: ${error}`));
  }

  private async checkHires() {
    let changed = false;
    for (const hire of this.store.list()) {
      if (this.arrived(hire) || (await this.closed(hire))) {
        this.store.remove(hire.agent.id);
        changed = true;
      }
    }
    if (changed) {
      this.floorPlanLoader.reload();
    }
  }

  private arrived({ agent }: Hire) {
    return existsSync(join(this.workspaceRoot, this.config.agents, `${agent.id}${AGENT_FILE_EXTENSION}`));
  }

  private async closed({ pullRequest }: Hire) {
    const state = await this.run(
      "gh",
      ["pr", "view", pullRequest.url, "--json", "state", "--jq", ".state"],
      this.workspaceRoot
    );

    return state === PULL_REQUEST_STATE.closed;
  }
}
