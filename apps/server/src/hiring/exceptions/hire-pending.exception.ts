import { ConflictException } from "@nestjs/common";

export class HirePendingException extends ConflictException {
  constructor(agentId: string, url: string) {
    super(`${agentId} is already being hired in ${url}`);
  }
}
