import { Logger } from "@nestjs/common";
import { NestFactory } from "@nestjs/core";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { AppModule } from "../app.module";
import { configureOfficeApp } from "../configure-office-app";
import { findPageDirectory } from "../page/utils/find-page-directory";
import { OFFICE_SETTINGS } from "../settings/const";
import type { OfficeSettings } from "../settings/types/office-settings";
import { findOfficeRoot } from "../workspace/utils/find-office-root";
import { findWorkspaceRoot } from "../workspace/utils/find-workspace-root";
import { NO_OPEN_FLAG } from "./const";
import { checkSetupFinished } from "./utils/check-setup-finished";
import { openInBrowser } from "./utils/open-in-browser";

/**
 * `agent-office`: starts the office in the workspace it runs in, once setup has finished there, and
 * opens it in the default browser unless `--no-open` is given.
 */
export const startOffice = async (args: string[], officeDirectory: string) => {
  checkSetupFinished(findWorkspaceRoot(process.cwd()), process.env);

  const app = await NestFactory.create<NestExpressApplication>(AppModule);
  const { officeUrl } = app.get<OfficeSettings>(OFFICE_SETTINGS);
  const { hostname, port } = new URL(officeUrl);
  configureOfficeApp(app, findPageDirectory(findOfficeRoot(officeDirectory)));
  await app.listen(port ? Number(port) : 80, hostname);

  new Logger("OfficeLaunch").log({ message: "the office is open", officeUrl });
  if (!args.includes(NO_OPEN_FLAG)) {
    openInBrowser(officeUrl);
  }
};
