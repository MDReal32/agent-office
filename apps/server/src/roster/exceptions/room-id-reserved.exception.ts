import { ConflictException } from "@nestjs/common";

export class RoomIdReservedException extends ConflictException {
  constructor(roomId: string) {
    super(`${roomId} is one of the office's own rooms, so no room may be called that`);
  }
}
