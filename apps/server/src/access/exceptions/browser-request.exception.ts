import { ForbiddenException } from "@nestjs/common";

export class BrowserRequestException extends ForbiddenException {
  constructor() {
    super("activity is reported by Claude Code's hooks, never by a web page");
  }
}
