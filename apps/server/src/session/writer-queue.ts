import { OFFICE_EVENT } from "@agent-office/api";
import { Logger } from "@nestjs/common";
import type { Subscription } from "rxjs";

import type { ReadCheckoutState } from "../checkout/types/read-checkout-state";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeWorkTracker } from "../events/office-work-tracker.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { WRITER_RECHECK_INTERVAL_MS } from "./const";
import type { DeliverHeldMessage } from "./types/deliver-held-message";
import type { HeldWriterMessage } from "./types/held-writer-message";
import type { QueuedWriterMessage } from "./types/queued-writer-message";
import { describeBusyActors } from "./utils/describe-busy-actors";
import { describeWriterWait } from "./utils/describe-writer-wait";

/**
 * A writer with `clean-checkout` changes the checkout everyone works in, so a request to it starts
 * only when nothing else is working and the checkout is clean and pushed. Until then the request is
 * held, in order, and the writer says what it is waiting for. The queue looks again whenever someone
 * starts or stops working, and every `WRITER_RECHECK_INTERVAL_MS` while anything is held, since the
 * checkout changes without an event.
 */
export class WriterQueue {
  private readonly logger = new Logger(WriterQueue.name);
  private readonly held: QueuedWriterMessage[] = [];
  private readonly subscription: Subscription;
  private interval: NodeJS.Timeout | null = null;
  private running: Promise<void> | null = null;
  private rerun = false;

  constructor(
    private readonly writerId: string,
    private readonly tracker: OfficeWorkTracker,
    private readonly readCheckoutState: ReadCheckoutState,
    private readonly events: OfficeEventBus,
    private readonly floorPlan: FloorPlanService
  ) {
    this.subscription = this.tracker.changes().subscribe(() => this.checkInBackground());
  }

  close() {
    this.subscription.unsubscribe();
    this.stopInterval();
  }

  isWorking() {
    return this.tracker.isWorking(this.writerId);
  }

  /**
   * Hands the message to `deliver` once the office is free, which is at once when it is, and after
   * the messages held before it otherwise.
   */
  async submit(message: HeldWriterMessage, deliver: DeliverHeldMessage) {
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
    this.check().catch(error =>
      this.logger.error({ message: "a writer's held requests could not be checked", writerId: this.writerId, error })
    );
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
    const busy = describeBusyActors(this.tracker.busyActors(this.writerId), this.floorPlan.current().occupants);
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
      actorId: this.writerId,
      text: describeWriterWait(reasons),
      conversationId: this.writerId
    });
  }

  private startInterval() {
    this.interval ??= setInterval(() => this.checkInBackground(), WRITER_RECHECK_INTERVAL_MS);
  }

  private stopInterval() {
    if (this.interval) {
      clearInterval(this.interval);
      this.interval = null;
    }
  }
}
