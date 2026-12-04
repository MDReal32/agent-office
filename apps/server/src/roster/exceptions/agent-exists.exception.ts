import { ConflictException } from "@nestjs/common";

export class AgentExistsException extends ConflictException {
  constructor(agentId: string) {
    super(`the office already has an agent called ${agentId}`);
  }
}
