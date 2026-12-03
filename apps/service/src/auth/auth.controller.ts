import { Body, Controller, HttpCode, HttpStatus, Post } from "@nestjs/common";

import { AuthService } from "./auth.service";
import { GithubTokenDto } from "./dto/github-token.dto";
import { PasswordSignInDto } from "./dto/password-sign-in.dto";

@Controller({ path: "auth", version: "1" })
export class AuthController {
  constructor(private readonly auth: AuthService) {}

  @Post("token")
  @HttpCode(HttpStatus.OK)
  token(@Body() body: PasswordSignInDto) {
    return this.auth.signInWithPassword(body);
  }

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
