import { NestFactory } from "@nestjs/core";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { AppModule } from "./app.module";
import { configureOfficeApp } from "./configure-office-app";
import { env } from "./env";

const { hostname, port } = new URL(env.OFFICE_API_URL);

const app = await NestFactory.create<NestExpressApplication>(AppModule);

configureOfficeApp(app);

await app.listen(port ? Number(port) : 80, hostname);
