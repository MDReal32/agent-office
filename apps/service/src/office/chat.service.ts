import type { SendMessageResponse } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";

import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { AgentConversationsService } from "../session/agent-conversations.service";
import { OfficeSessionService } from "../session/office-session.service";
import type { FounderMessage } from "../session/types/founder-message";
import { mentionableAgentIds } from "../session/utils/mentionable-agent-ids";
import { findAddressee } from "./utils/find-addressee";

/**
 * Hands each founder's message to the one it is for: PM, or a department agent directly, in
 * the agent's own conversation.
 */
@Injectable()
export class ChatService {
  constructor(
    private readonly floorPlan: FloorPlanService,
    private readonly pm: OfficeSessionService,
    private readonly agents: AgentConversationsService
  ) {}

  async send({ founderDeskId, text, images, conversationId }: FounderMessage) {
    const agentId = findAddressee(conversationId, text, mentionableAgentIds(this.floorPlan.current()));
    if (agentId === null) {
      this.pm.send(founderDeskId, text, images);
    } else {
      await this.agents.send(agentId, founderDeskId, text, images);
    }

    return { conversationId: agentId } satisfies SendMessageResponse;
  }
}
