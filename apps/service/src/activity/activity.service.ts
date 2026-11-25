import { Injectable } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import { KEPT_ACTIVITY_EVENTS } from "./const";
import { toActivityEvents } from "./to-activity-events";
import type { Activity } from "./types/activity";
import type { ActivityContext } from "./types/activity-context";
import { rememberSaidTexts } from "./utils/remember-said-texts";

/**
 * Shows the work of every Claude Code session in the workspace, not only the office's own: what the
 * hooks report is drawn at the same desks. Arrivals and the sessions' conversations are kept for
 * pages that connect later; the rest is sent live only.
 */
@Injectable()
export class ActivityService {
  private readonly context: ActivityContext;

  constructor(
    floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    images: ChatImageStoreService,
    history: OfficeHistoryService
  ) {
    this.context = {
      seatAgent: agentName => floorPlan.seat(agentName),
      seatSession: deskId => floorPlan.seatSession(deskId),
      handbacks: new Map(),
      said: rememberSaidTexts(history.readChat()),
      plans: new Map(),
      saveImage: image => images.save(image)
    };
  }

  record(activity: Activity) {
    for (const event of toActivityEvents(activity, this.context)) {
      if (KEPT_ACTIVITY_EVENTS.has(event.type)) {
        this.events.publish(event);
      } else {
        this.events.publishLive(event);
      }
    }
  }
}
