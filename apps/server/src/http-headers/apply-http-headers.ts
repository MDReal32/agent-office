import type { NestExpressApplication } from "@nestjs/platform-express";
import helmet from "helmet";
import responseTime from "response-time";

import { HELMET_X_HEADERS_OPTIONS } from "./const";
import { requestIdMiddleware } from "./request-id-middleware";

/**
 * Call once from bootstrap, right after `NestFactory.create`, so the middleware runs ahead of
 * every route and also covers 404 and exception responses.
 */
export const applyHttpHeaders = (app: NestExpressApplication) => {
  app.disable("x-powered-by");
  app.use(requestIdMiddleware);
  app.use(responseTime());
  app.use(helmet(HELMET_X_HEADERS_OPTIONS));
};
