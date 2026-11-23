import { ServiceUnavailableException } from "@nestjs/common";

export class AdminPanelUnavailableException extends ServiceUnavailableException {
  constructor(cause: unknown) {
    super("the admin panel could not confirm the sign-in, try again shortly", { cause });
  }
}
