import { ForbiddenException } from "@nestjs/common";

export class SuperadminRequiredException extends ForbiddenException {
  constructor() {
    super("only the office's superadmin may change its rooms and agents");
  }
}
