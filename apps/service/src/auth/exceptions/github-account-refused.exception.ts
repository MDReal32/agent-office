import { ForbiddenException } from "@nestjs/common";

export class GithubAccountRefusedException extends ForbiddenException {
  constructor() {
    super("only members of the example-org github organization can enter the office");
  }
}
