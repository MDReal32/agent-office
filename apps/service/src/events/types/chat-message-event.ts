import type { OFFICE_EVENT } from "../const";

export interface ChatMessageEvent {
  type: typeof OFFICE_EVENT.chatMessage;
  actorId: string;
  text: string;
}
