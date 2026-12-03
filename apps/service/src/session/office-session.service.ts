import { join } from "node:path";

import { type MessageImage, OFFICE_EVENT } from "@agent-office/api";
import { Inject, Injectable, Logger, type OnApplicationBootstrap, type OnApplicationShutdown } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { TaskRegistry } from "../events/task-registry";
import type { SessionLead } from "../events/types/session-lead";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../floor-plan/utils/build-floor-plan";
import { readDepartmentRoles } from "../floor-plan/utils/read-department-roles";
import { readPeople } from "../floor-plan/utils/read-people";
import { readPerson } from "../floor-plan/utils/read-person";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import { OFFICE_CONFIG, WORKSPACE_ROOT } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { AGENT_ENVIRONMENT, AGENT_SESSION_EXISTS, START_AGENT_SESSION } from "./const";
import { PmSessionNotReadyException } from "./exceptions/pm-session-not-ready.exception";
import { PromptQueue } from "./prompt-queue";
import type { AgentSession } from "./types/agent-session";
import type { AgentSessionExists } from "./types/agent-session-exists";
import type { StartAgentSession } from "./types/start-agent-session";
import { buildCoordinatorRole } from "./utils/build-coordinator-role";
import { buildSessionOptions } from "./utils/build-session-options";
import { createToolDenial } from "./utils/create-tool-denial";
import { publishFounderMessage } from "./utils/publish-founder-message";
import { relaySession } from "./utils/relay-session";
import { toUserMessage } from "./utils/to-user-message";

@Injectable()
export class OfficeSessionService implements OnApplicationBootstrap, OnApplicationShutdown {
  private readonly logger = new Logger(OfficeSessionService.name);
  private readonly prompts = new PromptQueue();
  private readonly tasks = new TaskRegistry();
  private session: AgentSession | null = null;
  private pmSessionId: string | null = null;
  private readonly lead: SessionLead;

  constructor(
    @Inject(START_AGENT_SESSION) private readonly startAgentSession: StartAgentSession,
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(OFFICE_CONFIG) private readonly config: OfficeConfig,
    @Inject(AGENT_ENVIRONMENT) private readonly agentEnvironment: Record<string, string | undefined>,
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly history: OfficeHistoryService,
    @Inject(AGENT_SESSION_EXISTS) private readonly agentSessionExists: AgentSessionExists,
    private readonly images: ChatImageStoreService
  ) {
    this.lead = { actorId: config.coordinator.agent, conversationId: null };
  }

  async onApplicationBootstrap() {
    this.pmSessionId = await this.findResumableSession();
    const session = this.startAgentSession({
      prompt: this.prompts,
      options: buildSessionOptions(
        this.workspaceRoot,
        this.agentEnvironment,
        createToolDenial(this.events, this.tasks, this.lead.actorId),
        this.pmSessionId,
        buildCoordinatorRole(this.workspaceRoot, this.config.coordinator)
      )
    });
    this.session = session;
    void this.relay(session);

    const agents = await session.supportedAgents();
    const agentNames = agents.map(({ name }) => name);
    this.floorPlan.furnish(
      buildFloorPlan(
        { coordinator: this.config.coordinator.agent, rooms: this.config.rooms },
        agentNames,
        readDepartmentRoles(this.workspaceRoot, this.config.departments),
        readPeople(this.workspaceRoot, this.config, agentNames),
        this.config.assistant.person ? readPerson(join(this.workspaceRoot, this.config.assistant.person)) : null
      )
    );
  }

  onApplicationShutdown() {
    this.prompts.close();
    this.session?.close();
  }

  send(founderDeskId: string, text: string, images: MessageImage[] = []) {
    publishFounderMessage(this.events, this.images, {
      founderDeskId,
      text,
      images,
      conversationId: this.lead.conversationId
    });
    this.prompts.push(toUserMessage(text, images));
  }

  /**
   * The plan's usage, as PM's session reads it from Claude: the office's sessions all run on the same
   * Claude login, so PM's stands for them all.
   */
  readPlanUsage() {
    if (!this.session) {
      throw new PmSessionNotReadyException();
    }

    return this.session.usage_EXPERIMENTAL_MAY_CHANGE_DO_NOT_RELY_ON_THIS_API_YET({ skipBehaviors: true });
  }

  /**
   * PM's session from before the last restart, so PM keeps the conversation, unless Claude Code no
   * longer has it.
   */
  private async findResumableSession() {
    const sessionId = this.history.readPmSessionId();
    if (sessionId === null) {
      return null;
    }
    if (await this.agentSessionExists(sessionId, this.workspaceRoot)) {
      return sessionId;
    }

    this.logger.warn({ message: "PM's last session is gone, so PM starts a new one", sessionId });
    return null;
  }

  private rememberSession(sessionId: string | undefined) {
    if (sessionId === undefined || sessionId === this.pmSessionId) {
      return;
    }

    this.pmSessionId = sessionId;
    this.history.writePmSessionId(sessionId);
  }

  private async relay(session: AgentSession) {
    const context = {
      lead: this.lead,
      tasks: this.tasks,
      seatAgent: (agentName: string) => this.floorPlan.seat(agentName)
    };

    try {
      await relaySession(session, context, this.events, sessionId => this.rememberSession(sessionId));
      this.events.publish({ type: OFFICE_EVENT.sessionEnded, reason: "closed" });
    } catch (error) {
      this.logger.error({ message: "the PM session stopped", error });
      this.events.publish({ type: OFFICE_EVENT.sessionEnded, reason: "failed" });
    }
  }
}
