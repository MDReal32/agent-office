import { ServiceUnavailableException } from "@nestjs/common";

export class GithubSignInNotConfiguredException extends ServiceUnavailableException {
  constructor() {
    super("sign-in with github is not set up for the office");
  }
}
