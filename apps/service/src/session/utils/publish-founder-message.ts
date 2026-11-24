import { type MessageImage, OFFICE_EVENT } from "@example-org/office-api";

import type { OfficeEventBus } from "../../events/office-event-bus.service";
import { FOUNDER_OCCUPANT } from "../../floor-plan/const";
import type { ChatImageStoreService } from "../../history/chat-image-store.service";

/**
 * Says the founder's message in the conversation it was written to, keeping its images and naming
 * them by id.
 */
export const publishFounderMessage = (
  events: OfficeEventBus,
  imageStore: ChatImageStoreService,
  message: FounderMessage
) => {
  const imageIds = message.images.map(image => imageStore.save(image));
  events.publish({
    type: OFFICE_EVENT.chatMessage,
    actorId: FOUNDER_OCCUPANT.id,
    text: message.text,
    conversationId: message.conversationId,
    ...(imageIds.length > 0 ? { imageIds } : {})
  });
};

interface FounderMessage {
  text: string;
  images: MessageImage[];
  conversationId: string | null;
}
