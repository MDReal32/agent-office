import { UnsupportedMediaTypeException } from "@nestjs/common";

export class ActivityNotJsonException extends UnsupportedMediaTypeException {
  constructor() {
    super("activity is accepted only as application/json");
  }
}
