import { UnauthorizedException } from "@nestjs/common";

export class InvalidOfficeTokenException extends UnauthorizedException {
  constructor() {
    super("a valid office token is required");
  }
}
