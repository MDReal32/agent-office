import { UnauthorizedException } from "@nestjs/common";

export class AdminSignInRequiredException extends UnauthorizedException {
  constructor() {
    super("sign in with an admin account to enter the office");
  }
}
