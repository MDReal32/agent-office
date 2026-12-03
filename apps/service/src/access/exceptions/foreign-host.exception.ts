import { ForbiddenException } from "@nestjs/common";

export class ForeignHostException extends ForbiddenException {
  constructor() {
    super("the office answers only on a loopback host");
  }
}
