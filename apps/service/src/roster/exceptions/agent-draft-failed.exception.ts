import { BadGatewayException } from "@nestjs/common";

export class AgentDraftFailedException extends BadGatewayException {
  constructor(reason: string) {
    super(`Claude could not draft the agent: ${reason}`);
  }
}
