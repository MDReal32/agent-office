import { OFFICE_EVENT } from "@example-org/office-api";
import { Inject, Injectable, Logger, type OnModuleDestroy } from "@nestjs/common";
import type { Subscription } from "rxjs";

import { READ_CHECKOUT_STATE } from "../checkout/const";
import type { ReadCheckoutState } from "../checkout/types/read-checkout-state";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeWorkTracker } from "../events/office-work-tracker.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { HR_AGENT, HR_RECHECK_INTERVAL_MS } from "./const";
import type { DeliverHeldMessage } from "./types/deliver-held-message";
import type { HeldHrMessage } from "./types/held-hr-message";
import type { QueuedHrMessage } from "./types/queued-hr-message";
import { describeBusyActors } from "./utils/describe-busy-actors";
import { describeHrWait } from "./utils/describe-hr-wait";

/**
 * HR changes the checkout everyone works in, so a request to it starts only when nothing else is
 * working and the checkout is clean and pushed. Until then the request is held, in order, and HR
 * says what it is waiting for. The queue looks again whenever someone starts or stops working, and
 * every `HR_RECHECK_INTERVAL_MS` while anything is held, since the checkout changes without an event.
 */
@Injectable()
export class HrQueue implements OnModuleDestroy {
  private readonly logger = new Logger(HrQueue.name);
  private readonly held: QueuedHrMessage[] = [];
  private readonly subscription: Subscription;
  private interval: NodeJS.Timeout | null = null;
  private running: Promise<void> | null = null;
  private rerun = false;

  constructor(
    private readonly tracker: OfficeWorkTracker,
    @Inject(READ_CHECKOUT_STATE) private readonly readCheckoutState: ReadCheckoutState,
    private readonly events: OfficeEventBus,
    private readonly floorPlan: FloorPlanService
  ) {
    this.subscription = this.tracker.changes().subscribe(() => this.checkInBackground());
  }

  onModuleDestroy() {
    this.subscription.unsubscribe();
    this.stopInterval();
  }

  isWorking() {
    return this.tracker.isWorking(HR_AGENT);
  }

  /**
   * Hands the message to `deliver` once the office is free, which is at once when it is, and after
   * the messages held before it otherwise.
   */
  async submit(message: HeldHrMessage, deliver: DeliverHeldMessage) {
    this.held.push({ message, deliver, announced: false });
    await this.check();
  }

  private check() {
    if (this.running) {
      this.rerun = true;
      return this.running;
    }

    this.running = this.checkUntilSettled().finally(() => {
      this.running = null;
    });

    return this.running;
  }

  private async checkUntilSettled() {
    do {
      this.rerun = false;
      await this.checkOnce();
    } while (this.rerun);
  }

  private checkInBackground() {
    this.check().catch(error => this.logger.error({ message: "HR's held requests could not be checked", error }));
  }

  private async checkOnce() {
    if (this.held.length === 0) {
      this.stopInterval();
      return;
    }

    const reasons = await this.findReasons();
    if (reasons.length > 0) {
      this.announce(reasons);
      this.startInterval();
      return;
    }

    this.stopInterval();
    await this.deliverHeld();
  }

  private async deliverHeld() {
    const batch = this.held.splice(0);
    for (const [index, queued] of batch.entries()) {
      try {
        await queued.deliver(queued.message);
      } catch (error) {
        this.held.unshift(...batch.slice(index + 1));
        if (this.held.length > 0) {
          this.startInterval();
        }
        throw error;
      }
    }
  }

  private async findReasons() {
    const busy = describeBusyActors(this.tracker.busyActors(HR_AGENT), this.floorPlan.current().occupants);
    try {
      return [...busy, ...(await this.readCheckoutState())];
    } catch (error) {
      this.logger.error({ message: "the checkout's state could not be read", error });
      return [...busy, "the checkout's state could not be read"];
    }
  }

  private announce(reasons: string[]) {
    if (this.held.every(({ announced }) => announced)) {
      return;
    }

    for (const queued of this.held) {
      queued.announced = true;
    }
    this.events.publish({
      type: OFFICE_EVENT.chatMessage,
      actorId: HR_AGENT,
      text: describeHrWait(reasons),
      conversationId: HR_AGENT
    });
  }

  private startInterval() {
    this.interval ??= setInterval(() => this.checkInBackground(), HR_RECHECK_INTERVAL_MS);
  }

  private stopInterval() {
    if (this.interval) {
      clearInterval(this.interval);
      this.interval = null;
    }
  }
}
