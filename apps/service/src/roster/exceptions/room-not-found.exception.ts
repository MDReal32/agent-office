import { NotFoundException } from "@nestjs/common";

export class RoomNotFoundException extends NotFoundException {
  constructor(roomId: string) {
    super(`the office has no room called ${roomId}`);
  }
}
