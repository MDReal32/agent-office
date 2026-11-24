import type { OfficeEvent } from "@example-org/office-api";

import { LIVE_ONLY_EVENTS } from "../../events/const";
import type { OfficeEventBus } from "../../events/office-event-bus.service";

export const publishSessionEvent = (events: OfficeEventBus, event: OfficeEvent) => {
  if (LIVE_ONLY_EVENTS.has(event.type)) {
    events.publishLive(event);
  } else {
    events.publish(event);
  }
};
