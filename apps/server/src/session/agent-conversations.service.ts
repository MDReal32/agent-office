import { randomUUID } from "node:crypto";

import { type MessageImage, OFFICE_EVENT } from "@agent-office/api";
import { Inject, Injectable, Logger, type OnApplicationShutdown } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { TaskRegistry } from "../events/task-registry";
import type { MappingContext } from "../events/types/mapping-context";
import type { SessionLead } from "../events/types/session-lead";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import { OfficeToolsService } from "../roster/office-tools.service";
import type { OfficeTools } from "../roster/types/office-tools";
import { OFFICE_CONFIG, WORKSPACE_ROOT } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import {
  AGENT_ENVIRONMENT,
  AGENT_INSTRUCTIONS,
  AGENT_SESSION_EXISTS,
  CALLED_ROLE_SETTINGS,
  START_AGENT_SESSION
} from "./const";
import { PromptQueue } from "./prompt-queue";
import type { AgentConversation } from "./types/agent-conversation";
import type { AgentSessionExists } from "./types/agent-session-exists";
import type { HeldWriterMessage } from "./types/held-writer-message";
import type { StartAgentSession } from "./types/start-agent-session";
import { buildSessionOptions } from "./utils/build-session-options";
import { buildWriterInstructions } from "./utils/build-writer-instructions";
import { createToolDenial } from "./utils/create-tool-denial";
import { createWriterToolApproval } from "./utils/create-writer-tool-approval";
import { publishFounderMessage } from "./utils/publish-founder-message";
import { relaySession } from "./utils/relay-session";
import { toUserMessage } from "./utils/to-user-message";
import { WriterQueues } from "./writer-queues.service";

/**
 * Runs the agents a founder writes to directly, each in a Claude Code session of its own with the
 * agent as its main thread, started on its first message and kept for the next, so the agent keeps
 * its conversation. The session's id is saved, so a restart resumes it. A writer's session may change
 * what its `writers` entry allows, and with `clean-checkout` its requests wait in a `WriterQueue` until
 * the office is free.
 */
@Injectable()
export class AgentConversationsService implements OnApplicationShutdown {
  private readonly logger = new Logger(AgentConversationsService.name);
  private readonly conversations = new Map<string, Promise<AgentConversation>>();

  constructor(
    @Inject(START_AGENT_SESSION) private readonly startAgentSession: StartAgentSession,
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "writers">,
    @Inject(AGENT_ENVIRONMENT) private readonly agentEnvironment: Record<string, string | undefined>,
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly history: OfficeHistoryService,
    @Inject(AGENT_SESSION_EXISTS) private readonly agentSessionExists: AgentSessionExists,
    private readonly images: ChatImageStoreService,
    private readonly writerQueues: WriterQueues,
    @Inject(OfficeToolsService) private readonly officeTools: OfficeTools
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
    const queue = this.writerQueues.find(agentId);
    if (queue && !queue.isWorking()) {
      await queue.submit({ text, images }, message => this.deliver(agentId, message));
      return;
    }

    await this.deliver(agentId, { text, images });
  }

  private async deliver(agentId: string, { text, images }: HeldWriterMessage) {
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
    const writer = this.config.writers[agentId];
    const session = this.startAgentSession({
      prompt: prompts,
      options: buildSessionOptions(
        this.workspaceRoot,
        this.agentEnvironment,
        writer
          ? createWriterToolApproval(this.events, tasks, agentId, this.workspaceRoot, writer)
          : createToolDenial(this.events, tasks, agentId),
        await this.findResumableSession(agentId),
        {
          agent: agentId,
          instructions: writer ? buildWriterInstructions(writer) : AGENT_INSTRUCTIONS,
          settings: CALLED_ROLE_SETTINGS
        },
        this.officeTools.createServer(agentId)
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
