import { applyHttpHeaders } from "@example-org/nest-http-headers";
import { VersioningType } from "@nestjs/common";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { OFFICE_API_PREFIX } from "./const";
import { REQUEST_BODY_LIMIT } from "./office/const";

/**
 * Everything about the app's routes and headers, shared by `main.ts` and the e2e tests so they test
 * the same paths the page and the hooks call.
 */
export const configureOfficeApp = (app: NestExpressApplication) => {
  applyHttpHeaders(app);
  app.useBodyParser("json", { limit: REQUEST_BODY_LIMIT });
  app.setGlobalPrefix(OFFICE_API_PREFIX);
  app.enableVersioning({ type: VersioningType.URI });
  app.enableShutdownHooks();
};
