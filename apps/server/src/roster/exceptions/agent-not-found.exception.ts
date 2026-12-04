import { NotFoundException } from "@nestjs/common";

export class AgentNotFoundException extends NotFoundException {
  constructor(agentId: string) {
    super(`the office has no agent called ${agentId}`);
  }
}
