import { applyHttpHeaders } from "@example-org/nest-http-headers";
import { VersioningType } from "@nestjs/common";
import { NestFactory } from "@nestjs/core";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { AppModule } from "./app.module";
import { env } from "./env";

const { hostname, port } = new URL(env.OFFICE_API_URL);

const app = await NestFactory.create<NestExpressApplication>(AppModule);

applyHttpHeaders(app);
app.setGlobalPrefix("api/office");
app.enableVersioning({ type: VersioningType.URI });
app.enableShutdownHooks();

await app.listen(port ? Number(port) : 80, hostname);
