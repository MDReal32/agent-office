import { ServiceUnavailableException } from "@nestjs/common";

export class PmSessionNotReadyException extends ServiceUnavailableException {
  constructor() {
    super("PM's session has not started yet");
  }
}
