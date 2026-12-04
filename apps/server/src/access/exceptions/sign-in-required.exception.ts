import { UnauthorizedException } from "@nestjs/common";

export class SignInRequiredException extends UnauthorizedException {
  constructor() {
    super("sign in to enter the office");
  }
}
