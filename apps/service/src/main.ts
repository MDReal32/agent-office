import { NestFactory } from "@nestjs/core";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { AppModule } from "./app.module";
import { configureOfficeApp } from "./configure-office-app";
import { env } from "./env";
import { findPageDirectory } from "./page/utils/find-page-directory";
import { findOfficeRoot } from "./workspace/utils/find-office-root";

const { hostname, port } = new URL(env.AGENT_OFFICE_URL);

const app = await NestFactory.create<NestExpressApplication>(AppModule);

configureOfficeApp(app, findPageDirectory(findOfficeRoot(import.meta.dirname)));

await app.listen(port ? Number(port) : 80, hostname);
