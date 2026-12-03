import { Module } from "@nestjs/common";

import { GithubModule } from "../github/github.module";
import { AccessTokensService } from "./access-tokens.service";
import { AuthController } from "./auth.controller";
import { AuthService } from "./auth.service";
import { GithubSignInsService } from "./github-sign-ins.service";
import { SuperadminService } from "./superadmin.service";

@Module({
  imports: [GithubModule],
  controllers: [AuthController],
  providers: [AuthService, AccessTokensService, GithubSignInsService, SuperadminService],
  exports: [AccessTokensService, SuperadminService]
})
export class AuthModule {}
