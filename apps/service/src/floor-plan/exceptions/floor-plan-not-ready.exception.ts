import { ServiceUnavailableException } from "@nestjs/common";

export class FloorPlanNotReadyException extends ServiceUnavailableException {
  constructor() {
    super("the office is still reading the workspace's rooms and agents");
  }
}
