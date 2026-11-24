import type { MessageImage, SendMessageResponse } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";

import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { AgentConversationsService } from "../session/agent-conversations.service";
import { OfficeSessionService } from "../session/office-session.service";
import { mentionableAgentIds } from "../session/utils/mentionable-agent-ids";
import { findAddressee } from "./utils/find-addressee";

/**
 * Hands each of the founder's messages to the one it is for: PM, or a department agent directly, in
 * the agent's own conversation.
 */
@Injectable()
export class ChatService {
  constructor(
    private readonly floorPlan: FloorPlanService,
    private readonly pm: OfficeSessionService,
    private readonly agents: AgentConversationsService
  ) {}

  async send(text: string, images: MessageImage[], conversationId: string | null) {
    const agentId = findAddressee(conversationId, text, mentionableAgentIds(this.floorPlan.current()));
    if (agentId === null) {
      this.pm.send(text, images);
    } else {
      await this.agents.send(agentId, text, images);
    }

    return { conversationId: agentId } satisfies SendMessageResponse;
  }
}
