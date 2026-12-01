import { OFFICE_EVENT, type OfficeEvent } from "@example-org/office-api";
import { Injectable, type OnModuleDestroy } from "@nestjs/common";
import { Subject, type Subscription } from "rxjs";

import { OfficeEventBus } from "./office-event-bus.service";

/**
 * Keeps who is working in the office: an actor starts when its work starts or it uses a tool, and
 * is idle again once its work or its turn finishes. It counts every actor the office hears of,
 * sessions outside the office included.
 */
@Injectable()
export class OfficeWorkTracker implements OnModuleDestroy {
  private readonly working = new Set<string>();
  private readonly changed = new Subject<void>();
  private readonly subscription: Subscription;

  constructor(events: OfficeEventBus) {
    this.subscription = events.stream().subscribe(event => this.apply(event));
  }

  onModuleDestroy() {
    this.subscription.unsubscribe();
    this.changed.complete();
  }

  isWorking(actorId: string) {
    return this.working.has(actorId);
  }

  busyActors(exceptActorId: string) {
    return [...this.working].filter(actorId => actorId !== exceptActorId);
  }

  changes() {
    return this.changed.asObservable();
  }

  private apply(event: OfficeEvent) {
    switch (event.type) {
      case OFFICE_EVENT.workStarted:
      case OFFICE_EVENT.workTool:
        this.setWorking(event.actorId, true);
        return;
      case OFFICE_EVENT.workFinished:
      case OFFICE_EVENT.turnFinished:
        this.setWorking(event.actorId, false);
        return;
      default:
        return;
    }
  }

  private setWorking(actorId: string, working: boolean) {
    const changed = working ? !this.working.has(actorId) : this.working.delete(actorId);
    if (working) {
      this.working.add(actorId);
    }
    if (changed) {
      this.changed.next();
    }
  }
}
