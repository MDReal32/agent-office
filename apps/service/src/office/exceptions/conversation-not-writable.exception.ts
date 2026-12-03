import { BadRequestException } from "@nestjs/common";

export class ConversationNotWritableException extends BadRequestException {
  constructor(conversationId: string) {
    super(`the office can't write to ${conversationId}: only PM and the department agents take messages here`);
  }
}
