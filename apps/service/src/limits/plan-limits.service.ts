import type { PlanLimits } from "@example-org/office-api";
import { Injectable, Logger } from "@nestjs/common";

import { OfficeSessionService } from "../session/office-session.service";
import { PLAN_LIMITS_CACHE_MS, UNAVAILABLE_PLAN_LIMITS } from "./const";
import { toPlanLimits } from "./utils/to-plan-limits";

/**
 * The Claude plan's 5-hour and weekly limits for the page's meter. They come from the SDK's
 * experimental usage method, so a reading that fails is logged and shown as unavailable rather than
 * failing the page.
 */
@Injectable()
export class PlanLimitsService {
  private readonly logger = new Logger(PlanLimitsService.name);
  private reading: { at: number; limits: Promise<PlanLimits> } | null = null;

  constructor(private readonly pm: OfficeSessionService) {}

  current() {
    const now = Date.now();
    if (this.reading && now - this.reading.at < PLAN_LIMITS_CACHE_MS) {
      return this.reading.limits;
    }

    const limits = this.read();
    this.reading = { at: now, limits };
    return limits;
  }

  private async read() {
    try {
      return toPlanLimits(await this.pm.readPlanUsage());
    } catch (error) {
      this.logger.warn({ message: "the plan's limits can't be read", error });
      this.reading = null;
      return UNAVAILABLE_PLAN_LIMITS;
    }
  }
}
