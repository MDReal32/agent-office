import { NotFoundException } from "@nestjs/common";

export class ChatImageNotFoundException extends NotFoundException {
  constructor() {
    super("the office has no image with this id");
  }
}
