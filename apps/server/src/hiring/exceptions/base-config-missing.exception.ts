import { ConflictException } from "@nestjs/common";

export class BaseConfigMissingException extends ConflictException {
  constructor(baseBranch: string, configFile: string) {
    super(`${baseBranch} has no ${configFile} to add the agent's room to; set the office up on ${baseBranch} first`);
  }
}
