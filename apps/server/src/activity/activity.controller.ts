import { Body, Controller, HttpCode, HttpStatus, Post } from "@nestjs/common";
import { ZodValidationPipe } from "nestjs-zod";

import { ActivityService } from "./activity.service";
import { ACTIVITY_PATH } from "./const";
import { activitySchema } from "./schema/activity.schema";
import type { Activity } from "./types/activity";

/**
 * The activity is validated against its schema here rather than through a DTO, since a DTO class
 * cannot be made from a union of shapes.
 */
@Controller({ version: "1" })
export class ActivityController {
  constructor(private readonly activity: ActivityService) {}

  @Post(ACTIVITY_PATH)
  @HttpCode(HttpStatus.ACCEPTED)
  recordActivity(@Body(new ZodValidationPipe(activitySchema)) activity: Activity) {
    this.activity.record(activity);
  }
}
