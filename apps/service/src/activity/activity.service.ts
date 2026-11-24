import { OFFICE_EVENT } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { toActivityEvents } from "./to-activity-events";
import type { Activity } from "./types/activity";
import type { ActivityContext } from "./types/activity-context";

/**
 * Shows the work of every Claude Code session in the workspace, not only the office's own: what the
 * hooks report is drawn at the same desks. Arrivals are kept for pages that connect later, like the
 * floor plan they change; the rest is sent live only.
 */
@Injectable()
export class ActivityService {
  private readonly context: ActivityContext;

  constructor(
    floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus
  ) {
    this.context = { seatAgent: agentName => floorPlan.seat(agentName), handbacks: new Map() };
  }

  record(activity: Activity) {
    for (const event of toActivityEvents(activity, this.context)) {
      if (event.type === OFFICE_EVENT.occupantArrived) {
        this.events.publish(event);
      } else {
        this.events.publishLive(event);
      }
    }
  }
}
