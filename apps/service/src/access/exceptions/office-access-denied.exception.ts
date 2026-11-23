import { ForbiddenException } from "@nestjs/common";

export class OfficeAccessDeniedException extends ForbiddenException {
  constructor() {
    super("your admin roles do not include the office.use permission");
  }
}
