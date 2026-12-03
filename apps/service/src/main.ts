import { NestFactory } from "@nestjs/core";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { AppModule } from "./app.module";
import { configureOfficeApp } from "./configure-office-app";
import { findPageDirectory } from "./page/utils/find-page-directory";
import { OFFICE_SETTINGS } from "./settings/const";
import type { OfficeSettings } from "./settings/types/office-settings";
import { findOfficeRoot } from "./workspace/utils/find-office-root";

const app = await NestFactory.create<NestExpressApplication>(AppModule);
const { hostname, port } = new URL(app.get<OfficeSettings>(OFFICE_SETTINGS).officeUrl);

configureOfficeApp(app, findPageDirectory(findOfficeRoot(import.meta.dirname)));

await app.listen(port ? Number(port) : 80, hostname);
