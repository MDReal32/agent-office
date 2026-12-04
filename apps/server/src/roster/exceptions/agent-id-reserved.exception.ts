import { ConflictException } from "@nestjs/common";

export class AgentIdReservedException extends ConflictException {
  constructor(agentId: string) {
    super(`${agentId} is kept for the office's own desks, so no agent may be called that`);
  }
}
