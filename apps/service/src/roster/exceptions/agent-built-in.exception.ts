import { ConflictException } from "@nestjs/common";

export class AgentBuiltInException extends ConflictException {
  constructor(agentId: string) {
    super(`${agentId} is built into the office, so it can be changed but not removed`);
  }
}
