import {
  Body,
  Controller,
  Get,
  Header,
  HttpCode,
  HttpStatus,
  type MessageEvent,
  Param,
  Post,
  Sse,
  StreamableFile
} from "@nestjs/common";
import type { Observable } from "rxjs";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { PlanLimitsService } from "../limits/plan-limits.service";
import { ChatService } from "./chat.service";
import { CHAT_IMAGE_CACHE_CONTROL } from "./const";
import { ChatImageParamsDto } from "./dto/chat-image-params.dto";
import { SendMessageDto } from "./dto/send-message.dto";
import { toEventStream } from "./utils/to-event-stream";

@Controller({ version: "1" })
export class OfficeController {
  constructor(
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly chat: ChatService,
    private readonly images: ChatImageStoreService,
    private readonly limits: PlanLimitsService
  ) {}

  @Get("floor-plan")
  currentFloorPlan() {
    return this.floorPlan.current();
  }

  @Get("limits")
  planLimits() {
    return this.limits.current();
  }

  @Sse("events")
  streamEvents(): Observable<MessageEvent> {
    return toEventStream(this.events.stream());
  }

  @Post("messages")
  @HttpCode(HttpStatus.ACCEPTED)
  sendMessage(@Body() { text, images, conversationId }: SendMessageDto) {
    return this.chat.send(text, images, conversationId);
  }

  @Get("images/:imageId")
  @Header("Cache-Control", CHAT_IMAGE_CACHE_CONTROL)
  chatImage(@Param() { imageId }: ChatImageParamsDto) {
    const { mediaType, bytes } = this.images.read(imageId);
    return new StreamableFile(bytes, { type: mediaType });
  }
}
