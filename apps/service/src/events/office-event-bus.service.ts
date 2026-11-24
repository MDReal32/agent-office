import type { OfficeEvent } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";
import { merge, ReplaySubject, Subject } from "rxjs";

import { EVENT_REPLAY_LIMIT } from "./const";

/**
 * `publish` keeps an event for pages that connect later, up to `EVENT_REPLAY_LIMIT`. `publishLive`
 * only sends it to pages connected now, for the busy activity of sessions outside the office, which
 * would otherwise push the office's own chat out of the replay.
 */
@Injectable()
export class OfficeEventBus {
  private readonly events = new ReplaySubject<OfficeEvent>(EVENT_REPLAY_LIMIT);
  private readonly liveEvents = new Subject<OfficeEvent>();

  publish(event: OfficeEvent) {
    this.events.next(event);
  }

  publishLive(event: OfficeEvent) {
    this.liveEvents.next(event);
  }

  stream() {
    return merge(this.events.asObservable(), this.liveEvents.asObservable());
  }
}
