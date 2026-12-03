import { Body, Controller, HttpCode, HttpStatus, Post } from "@nestjs/common";

import { AuthService } from "./auth.service";
import { GithubTokenDto } from "./dto/github-token.dto";

@Controller({ path: "auth", version: "1" })
export class AuthController {
  constructor(private readonly auth: AuthService) {}

  @Post("github/sign-ins")
  startGithubSignIn() {
    return this.auth.startGithubSignIn();
  }

  @Post("github/token")
  @HttpCode(HttpStatus.OK)
  githubToken(@Body() body: GithubTokenDto) {
    return this.auth.finishGithubSignIn(body);
  }
}
