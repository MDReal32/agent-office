import type { OfficeEvent } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";
import { ReplaySubject } from "rxjs";

import { EVENT_REPLAY_LIMIT } from "./const";

@Injectable()
export class OfficeEventBus {
  private readonly events = new ReplaySubject<OfficeEvent>(EVENT_REPLAY_LIMIT);

  publish(event: OfficeEvent) {
    this.events.next(event);
  }

  stream() {
    return this.events.asObservable();
  }
}
