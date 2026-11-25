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

import { CurrentFounderDeskId } from "../access/decorators/current-founder-desk-id";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { PlanLimitsService } from "../limits/plan-limits.service";
import { ChatService } from "./chat.service";
import { CHAT_IMAGE_CACHE_CONTROL } from "./const";
import { ChatImageParamsDto } from "./dto/chat-image-params.dto";
import { SendMessageDto } from "./dto/send-message.dto";
import { FounderDesksService } from "./founder-desks.service";
import { toEventStream } from "./utils/to-event-stream";

@Controller({ version: "1" })
export class OfficeController {
  constructor(
    private readonly founderDesks: FounderDesksService,
    private readonly events: OfficeEventBus,
    private readonly chat: ChatService,
    private readonly images: ChatImageStoreService,
    private readonly limits: PlanLimitsService
  ) {}

  /**
   * The page reads the floor plan each time it connects, so reading it is how a founder enters the
   * office and takes their desk.
   */
  @Get("floor-plan")
  currentFloorPlan(@CurrentFounderDeskId() founderDeskId: string) {
    return this.founderDesks.enter(founderDeskId);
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
  sendMessage(@CurrentFounderDeskId() founderDeskId: string, @Body() { text, images, conversationId }: SendMessageDto) {
    return this.chat.send({ founderDeskId, text, images, conversationId });
  }

  @Get("images/:imageId")
  @Header("Cache-Control", CHAT_IMAGE_CACHE_CONTROL)
  chatImage(@Param() { imageId }: ChatImageParamsDto) {
    const { mediaType, bytes } = this.images.read(imageId);
    return new StreamableFile(bytes, { type: mediaType });
  }
}
