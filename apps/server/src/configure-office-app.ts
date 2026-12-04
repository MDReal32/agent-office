import { VersioningType } from "@nestjs/common";
import type { NestExpressApplication } from "@nestjs/platform-express";

import { OFFICE_API_PREFIX } from "./const";
import { applyHttpHeaders } from "./http-headers/apply-http-headers";
import { REQUEST_BODY_LIMIT } from "./office/const";
import { servePage } from "./page/serve-page";

/**
 * Everything about the app's routes and headers, shared by `main.ts` and the e2e tests so they test
 * the same paths the page and the hooks call. `pageDirectory` is the page's build to serve beside the
 * API, or null to serve the API alone.
 */
export const configureOfficeApp = (app: NestExpressApplication, pageDirectory: string | null = null) => {
  applyHttpHeaders(app);
  if (pageDirectory) {
    servePage(app, pageDirectory);
  }
  app.useBodyParser("json", { limit: REQUEST_BODY_LIMIT });
  app.setGlobalPrefix(OFFICE_API_PREFIX);
  app.enableVersioning({ type: VersioningType.URI });
  app.enableShutdownHooks();
};
