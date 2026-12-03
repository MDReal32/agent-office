import { ConflictException } from "@nestjs/common";

export class DepartmentTakenException extends ConflictException {
  constructor(department: string, roomId: string) {
    super(`the ${department} department already sits in the ${roomId} room`);
  }
}
