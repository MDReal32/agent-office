import { ConflictException } from "@nestjs/common";

export class RoomExistsException extends ConflictException {
  constructor(roomId: string) {
    super(`the office already has a room called ${roomId}`);
  }
}
