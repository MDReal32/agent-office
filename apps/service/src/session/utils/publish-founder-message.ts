import { OFFICE_EVENT } from "@example-org/office-api";

import type { OfficeEventBus } from "../../events/office-event-bus.service";
import type { ChatImageStoreService } from "../../history/chat-image-store.service";
import type { FounderMessage } from "../types/founder-message";

/**
 * Says the founder's message from their own desk in the conversation it was written to, keeping its
 * images and naming them by id.
 */
export const publishFounderMessage = (
  events: OfficeEventBus,
  imageStore: ChatImageStoreService,
  message: FounderMessage
) => {
  const imageIds = message.images.map(image => imageStore.save(image));
  events.publish({
    type: OFFICE_EVENT.chatMessage,
    actorId: message.founderDeskId,
    text: message.text,
    conversationId: message.conversationId,
    ...(imageIds.length > 0 ? { imageIds } : {})
  });
};
