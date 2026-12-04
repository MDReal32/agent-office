import { Inject, Injectable, type OnModuleDestroy } from "@nestjs/common";

import { READ_CHECKOUT_STATE } from "../checkout/const";
import type { ReadCheckoutState } from "../checkout/types/read-checkout-state";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeWorkTracker } from "../events/office-work-tracker.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { OFFICE_CONFIG } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { WriterQueue } from "./writer-queue";

/**
 * One `WriterQueue` for each writer whose requests wait for a clean checkout.
 */
@Injectable()
export class WriterQueues implements OnModuleDestroy {
  private readonly queues: Map<string, WriterQueue>;

  constructor(
    @Inject(OFFICE_CONFIG) config: Pick<OfficeConfig, "writers">,
    tracker: OfficeWorkTracker,
    @Inject(READ_CHECKOUT_STATE) readCheckoutState: ReadCheckoutState,
    events: OfficeEventBus,
    floorPlan: FloorPlanService
  ) {
    this.queues = new Map(
      Object.entries(config.writers)
        .filter(([, writer]) => writer.cleanCheckout)
        .map(([writerId]) => [writerId, new WriterQueue(writerId, tracker, readCheckoutState, events, floorPlan)])
    );
  }

  onModuleDestroy() {
    for (const queue of this.queues.values()) {
      queue.close();
    }
  }

  find(agentId: string) {
    return this.queues.get(agentId) ?? null;
  }
}
