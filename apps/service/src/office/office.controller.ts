import { Body, Controller, Get, HttpCode, HttpStatus, type MessageEvent, Post, Sse } from "@nestjs/common";
import { map, type Observable } from "rxjs";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { OfficeSessionService } from "../session/office-session.service";
import { SendMessageDto } from "./dto/send-message.dto";

@Controller({ version: "1" })
export class OfficeController {
  constructor(
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly session: OfficeSessionService
  ) {}

  @Get("floor-plan")
  currentFloorPlan() {
    return this.floorPlan.current();
  }

  @Sse("events")
  streamEvents(): Observable<MessageEvent> {
    return this.events.stream().pipe(map(event => ({ data: event })));
  }

  @Post("messages")
  @HttpCode(HttpStatus.ACCEPTED)
  sendMessage(@Body() { text }: SendMessageDto) {
    this.session.send(text);
  }
}
