import { UnauthorizedException } from "@nestjs/common";

export class InvalidGithubSignInException extends UnauthorizedException {
  constructor() {
    super("the github sign-in expired or was already used, start it again");
  }
}
