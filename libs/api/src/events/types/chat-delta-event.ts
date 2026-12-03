import type { OFFICE_EVENT } from "../const";

/**
 * The next piece of a chat message while it is being written, as the Messages API streams it. The
 * whole message follows as a `chat.message` from the same actor in the same conversation, which takes
 * the pieces' place. Pieces are sent only to the pages connected at the time.
 */
export interface ChatDeltaEvent {
  type: typeof OFFICE_EVENT.chatDelta;
  actorId: string;
  text: string;
  conversationId: string | null;
}
