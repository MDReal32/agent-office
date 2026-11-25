import { BadGatewayException } from "@nestjs/common";

export class GithubUnavailableException extends BadGatewayException {
  constructor() {
    super("github could not answer the request");
  }
}
