import { Module } from "@nestjs/common";
import { APP_PIPE } from "@nestjs/core";
import { ZodValidationPipe } from "nestjs-zod";

import { AccessModule } from "./access/access.module";
import { DatabaseModule } from "./database/database.module";
import { OfficeModule } from "./office/office.module";
import { SettingsModule } from "./settings/settings.module";
import { WorkspaceModule } from "./workspace/workspace.module";

@Module({
  imports: [WorkspaceModule, DatabaseModule, SettingsModule, AccessModule, OfficeModule],
  providers: [{ provide: APP_PIPE, useClass: ZodValidationPipe }]
})
export class AppModule {}
