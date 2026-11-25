import { OFFICE_EVENT } from "@example-org/office-api";
import { Injectable, type OnModuleDestroy } from "@nestjs/common";
import { defer, finalize, type Observable } from "rxjs";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { FOUNDER_AWAY_GRACE_MS } from "./const";

/**
 * Sits a founder at their desk while they have the office page open, counting every open event
 * stream, so a second tab or a reload never empties the desk. The desk itself stays: only the founder
 * comes and goes.
 */
@Injectable()
export class FounderDesksService implements OnModuleDestroy {
  private readonly openStreams = new Map<string, number>();
  private readonly leaving = new Map<string, NodeJS.Timeout>();

  constructor(
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus
  ) {}

  attend<T>(founderDeskId: string, stream: Observable<T>) {
    return defer(() => {
      this.arrive(founderDeskId);
      return stream.pipe(finalize(() => this.depart(founderDeskId)));
    });
  }

  onModuleDestroy() {
    for (const timer of this.leaving.values()) {
      clearTimeout(timer);
    }
  }

  private arrive(founderDeskId: string) {
    this.openStreams.set(founderDeskId, (this.openStreams.get(founderDeskId) ?? 0) + 1);
    const leaving = this.leaving.get(founderDeskId);
    if (leaving) {
      clearTimeout(leaving);
      this.leaving.delete(founderDeskId);
      return;
    }
    if (this.floorPlan.current().present.includes(founderDeskId)) {
      return;
    }

    const { occupant, arrived } = this.floorPlan.seatFounder(founderDeskId);
    if (arrived) {
      this.events.publish({ type: OFFICE_EVENT.occupantArrived, occupant });
    }
    this.setPresent(founderDeskId, true);
  }

  /**
   * A page that reloads or reconnects closes its stream and opens another a moment later, so the
   * founder leaves only once no stream of theirs has been open for `FOUNDER_AWAY_GRACE_MS`.
   */
  private depart(founderDeskId: string) {
    const remaining = (this.openStreams.get(founderDeskId) ?? 1) - 1;
    if (remaining > 0) {
      this.openStreams.set(founderDeskId, remaining);
      return;
    }

    this.openStreams.delete(founderDeskId);
    const timer = setTimeout(() => {
      this.leaving.delete(founderDeskId);
      this.setPresent(founderDeskId, false);
    }, FOUNDER_AWAY_GRACE_MS);
    this.leaving.set(founderDeskId, timer);
  }

  private setPresent(founderDeskId: string, present: boolean) {
    this.floorPlan.setPresent(founderDeskId, present);
    this.events.publish({ type: OFFICE_EVENT.presenceChanged, actorId: founderDeskId, present });
  }
}
