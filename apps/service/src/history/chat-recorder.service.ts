import { OFFICE_EVENT } from "@example-org/office-api";
import { Injectable, type OnModuleDestroy, type OnModuleInit } from "@nestjs/common";
import type { Subscription } from "rxjs";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeHistoryService } from "./office-history.service";
import { toChatRecord } from "./utils/to-chat-record";

/**
 * Brings the chat back when the service starts, as one `chat.restored` event, and writes down every
 * message said after that.
 */
@Injectable()
export class ChatRecorderService implements OnModuleInit, OnModuleDestroy {
  private subscription: Subscription | null = null;

  constructor(
    private readonly history: OfficeHistoryService,
    private readonly events: OfficeEventBus
  ) {}

  onModuleInit() {
    const messages = this.history.readChat();
    if (messages.length > 0) {
      this.events.publish({ type: OFFICE_EVENT.chatRestored, messages });
    }

    this.subscription = this.events.stream().subscribe(event => {
      const record = toChatRecord(event);
      if (record) {
        this.history.appendChat(record);
      }
    });
  }

  onModuleDestroy() {
    this.subscription?.unsubscribe();
  }
}
