import { ForbiddenException } from "@nestjs/common";

export class GithubAccountRefusedException extends ForbiddenException {
  constructor() {
    super("only members of the office's GitHub organization can enter the office");
  }
}
