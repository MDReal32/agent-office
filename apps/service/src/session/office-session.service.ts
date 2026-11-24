import { join } from "node:path";

import type { CanUseTool } from "@anthropic-ai/claude-agent-sdk";
import { type MessageImage, OFFICE_EVENT } from "@example-org/office-api";
import { Inject, Injectable, Logger, type OnApplicationBootstrap, type OnApplicationShutdown } from "@nestjs/common";

import { LIVE_ONLY_EVENTS } from "../events/const";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { TaskRegistry } from "../events/task-registry";
import { toOfficeEvents } from "../events/to-office-events";
import type { MappingContext } from "../events/types/mapping-context";
import { ASSISTANT_PERSON_FILE, FOUNDER_OCCUPANT, PM_OCCUPANT } from "../floor-plan/const";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../floor-plan/utils/build-floor-plan";
import { readDepartmentRoles } from "../floor-plan/utils/read-department-roles";
import { readPeople } from "../floor-plan/utils/read-people";
import { readPerson } from "../floor-plan/utils/read-person";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import {
  AGENT_ENVIRONMENT,
  AGENT_SESSION_EXISTS,
  READ_ONLY_DENIAL,
  START_AGENT_SESSION,
  WORKSPACE_ROOT
} from "./const";
import { PromptQueue } from "./prompt-queue";
import type { AgentSession } from "./types/agent-session";
import type { AgentSessionExists } from "./types/agent-session-exists";
import type { StartAgentSession } from "./types/start-agent-session";
import { buildSessionOptions } from "./utils/build-session-options";
import { findMentionedAgent } from "./utils/find-mentioned-agent";
import { mentionableAgentIds } from "./utils/mentionable-agent-ids";
import { toPmPrompt } from "./utils/to-pm-prompt";
import { toUserMessage } from "./utils/to-user-message";

@Injectable()
export class OfficeSessionService implements OnApplicationBootstrap, OnApplicationShutdown {
  private readonly logger = new Logger(OfficeSessionService.name);
  private readonly prompts = new PromptQueue();
  private readonly tasks = new TaskRegistry();
  private session: AgentSession | null = null;
  private pmSessionId: string | null = null;

  constructor(
    @Inject(START_AGENT_SESSION) private readonly startAgentSession: StartAgentSession,
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(AGENT_ENVIRONMENT) private readonly agentEnvironment: Record<string, string | undefined>,
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly history: OfficeHistoryService,
    @Inject(AGENT_SESSION_EXISTS) private readonly agentSessionExists: AgentSessionExists,
    private readonly images: ChatImageStoreService
  ) {}

  async onApplicationBootstrap() {
    this.pmSessionId = await this.findResumableSession();
    const session = this.startAgentSession({
      prompt: this.prompts,
      options: buildSessionOptions(this.workspaceRoot, this.agentEnvironment, this.denyToolUse, this.pmSessionId)
    });
    this.session = session;
    void this.relay(session);

    const agents = await session.supportedAgents();
    const agentNames = agents.map(({ name }) => name);
    this.floorPlan.furnish(
      buildFloorPlan(
        agentNames,
        readDepartmentRoles(this.workspaceRoot),
        readPeople(this.workspaceRoot, agentNames),
        readPerson(join(this.workspaceRoot, ASSISTANT_PERSON_FILE))
      )
    );
  }

  onApplicationShutdown() {
    this.prompts.close();
    this.session?.close();
  }

  send(text: string, images: MessageImage[] = []) {
    const mentionedAgent = findMentionedAgent(text, mentionableAgentIds(this.floorPlan.current()));
    const imageIds = images.map(image => this.images.save(image));
    this.events.publish({
      type: OFFICE_EVENT.chatMessage,
      actorId: FOUNDER_OCCUPANT.id,
      text,
      conversationId: null,
      ...(imageIds.length > 0 ? { imageIds } : {})
    });
    this.prompts.push(toUserMessage(toPmPrompt(text, mentionedAgent), images));
  }

  // TODO: ask the founders through the page instead of denying, once the office has its approvals panel.
  private readonly denyToolUse: CanUseTool = async (toolName, _input, { agentID }) => {
    const actorId = agentID ? this.tasks.occupantOfTask(agentID) : PM_OCCUPANT.id;
    this.events.publish({ type: OFFICE_EVENT.permissionDenied, actorId, tool: toolName });

    return { behavior: "deny", message: READ_ONLY_DENIAL };
  };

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
    const context: MappingContext = {
      tasks: this.tasks,
      seatAgent: agentName => this.floorPlan.seat(agentName)
    };

    try {
      for await (const message of session) {
        this.rememberSession(message.session_id);
        for (const event of toOfficeEvents(message, context)) {
          if (LIVE_ONLY_EVENTS.has(event.type)) {
            this.events.publishLive(event);
          } else {
            this.events.publish(event);
          }
        }
      }

      this.events.publish({ type: OFFICE_EVENT.sessionEnded, reason: "closed" });
    } catch (error) {
      this.logger.error({ message: "the PM session stopped", error });
      this.events.publish({ type: OFFICE_EVENT.sessionEnded, reason: "failed" });
    }
  }
}
