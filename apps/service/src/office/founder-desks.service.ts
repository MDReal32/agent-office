import { OFFICE_EVENT } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";

/**
 * Seats a founder at their own desk as they enter the office, and tells every page already open
 * that they arrived.
 */
@Injectable()
export class FounderDesksService {
  constructor(
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus
  ) {}

  enter(founderDeskId: string) {
    const { occupant, arrived } = this.floorPlan.seatFounder(founderDeskId);
    if (arrived) {
      this.events.publish({ type: OFFICE_EVENT.occupantArrived, occupant });
    }

    return this.floorPlan.current();
  }
}
