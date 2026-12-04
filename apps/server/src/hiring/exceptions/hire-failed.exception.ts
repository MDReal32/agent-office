import { BadGatewayException } from "@nestjs/common";

export class HireFailedException extends BadGatewayException {
  constructor(reason: string) {
    super(`the hire's pull request couldn't be opened: ${reason}`);
  }
}
