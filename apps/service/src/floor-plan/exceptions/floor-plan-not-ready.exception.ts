import { ServiceUnavailableException } from "@nestjs/common";

export class FloorPlanNotReadyException extends ServiceUnavailableException {
  constructor() {
    super("the office is still asking the PM session which agents it has");
  }
}
