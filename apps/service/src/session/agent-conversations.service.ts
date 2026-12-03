import { randomUUID } from "node:crypto";

import { type MessageImage, OFFICE_EVENT } from "@example-org/office-api";
import { Inject, Injectable, Logger, type OnApplicationShutdown } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { TaskRegistry } from "../events/task-registry";
import type { MappingContext } from "../events/types/mapping-context";
import type { SessionLead } from "../events/types/session-lead";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import {
  AGENT_ENVIRONMENT,
  AGENT_INSTRUCTIONS,
  AGENT_SESSION_EXISTS,
  CALLED_ROLE_SETTINGS,
  HR_AGENT,
  HR_INSTRUCTIONS,
  START_AGENT_SESSION,
  WORKSPACE_ROOT
} from "./const";
import { HrQueue } from "./hr-queue";
import { PromptQueue } from "./prompt-queue";
import type { AgentConversation } from "./types/agent-conversation";
import type { AgentSessionExists } from "./types/agent-session-exists";
import type { HeldHrMessage } from "./types/held-hr-message";
import type { StartAgentSession } from "./types/start-agent-session";
import { buildSessionOptions } from "./utils/build-session-options";
import { createHrToolApproval } from "./utils/create-hr-tool-approval";
import { createToolDenial } from "./utils/create-tool-denial";
import { publishFounderMessage } from "./utils/publish-founder-message";
import { relaySession } from "./utils/relay-session";
import { toUserMessage } from "./utils/to-user-message";

/**
 * Runs the department agents the founder writes to directly, each in a Claude Code session of its
 * own with the agent as its main thread, started on its first message and kept for the next, so the
 * agent keeps its conversation. The session's id is saved, so a restart resumes it. HR's requests wait
 * in `HrQueue` until the office is free, and HR's session may change the files it owns.
 */
@Injectable()
export class AgentConversationsService implements OnApplicationShutdown {
  private readonly logger = new Logger(AgentConversationsService.name);
  private readonly conversations = new Map<string, Promise<AgentConversation>>();

  constructor(
    @Inject(START_AGENT_SESSION) private readonly startAgentSession: StartAgentSession,
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(AGENT_ENVIRONMENT) private readonly agentEnvironment: Record<string, string | undefined>,
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly history: OfficeHistoryService,
    @Inject(AGENT_SESSION_EXISTS) private readonly agentSessionExists: AgentSessionExists,
    private readonly images: ChatImageStoreService,
    private readonly hrQueue: HrQueue
  ) {}

  onApplicationShutdown() {
    for (const conversation of this.conversations.values()) {
      void conversation.then(({ prompts, session }) => {
        prompts.close();
        session.close();
      });
    }
  }

  async send(agentId: string, founderDeskId: string, text: string, images: MessageImage[] = []) {
    publishFounderMessage(this.events, this.images, { founderDeskId, text, images, conversationId: agentId });
    if (agentId === HR_AGENT && !this.hrQueue.isWorking()) {
      await this.hrQueue.submit({ text, images }, message => this.deliver(agentId, message));
      return;
    }

    await this.deliver(agentId, { text, images });
  }

  private async deliver(agentId: string, { text, images }: HeldHrMessage) {
    this.events.publish({ type: OFFICE_EVENT.workStarted, actorId: agentId, taskId: randomUUID(), assignment: text });

    const known = this.conversations.get(agentId);
    const conversation = known ?? this.start(agentId);
    if (!known) {
      this.conversations.set(agentId, conversation);
    }

    (await conversation).prompts.push(toUserMessage(text, images));
  }

  private async start(agentId: string) {
    const lead: SessionLead = { actorId: agentId, conversationId: agentId };
    const tasks = new TaskRegistry();
    const prompts = new PromptQueue();
    const isHr = agentId === HR_AGENT;
    const session = this.startAgentSession({
      prompt: prompts,
      options: buildSessionOptions(
        this.workspaceRoot,
        this.agentEnvironment,
        isHr
          ? createHrToolApproval(this.events, tasks, agentId, this.workspaceRoot)
          : createToolDenial(this.events, tasks, agentId),
        await this.findResumableSession(agentId),
        {
          agent: agentId,
          instructions: isHr ? HR_INSTRUCTIONS : AGENT_INSTRUCTIONS,
          settings: CALLED_ROLE_SETTINGS
        }
      )
    });
    const context: MappingContext = { lead, tasks, seatAgent: agentName => this.floorPlan.seat(agentName) };
    void this.relay(agentId, session, context);

    return { prompts, session };
  }

  private async findResumableSession(agentId: string) {
    const sessionId = this.history.readAgentSessionId(agentId);
    if (sessionId === null || !(await this.agentSessionExists(sessionId, this.workspaceRoot))) {
      return null;
    }

    return sessionId;
  }

  /**
   * When the agent's session ends or fails, it is forgotten, so the founder's next message to the
   * agent starts it again, resuming what it was told so far.
   */
  private async relay(agentId: string, session: AgentConversation["session"], context: MappingContext) {
    let savedSessionId = this.history.readAgentSessionId(agentId);
    const remember = (sessionId: string | undefined) => {
      if (sessionId !== undefined && sessionId !== savedSessionId) {
        savedSessionId = sessionId;
        this.history.writeAgentSessionId(agentId, sessionId);
      }
    };

    try {
      await relaySession(session, context, this.events, remember);
    } catch (error) {
      this.logger.error({ message: "an agent's own session stopped", agentId, error });
      this.events.publish({
        type: OFFICE_EVENT.workFinished,
        actorId: agentId,
        taskId: savedSessionId ?? agentId,
        status: "failed",
        summary: "",
        usage: null,
        sessionId: savedSessionId ?? agentId
      });
    } finally {
      this.conversations.delete(agentId);
    }
  }
}
