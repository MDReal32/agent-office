import { type MiddlewareConsumer, Module, type NestModule, RequestMethod } from "@nestjs/common";

import { ACTIVITY_PATH } from "../activity/const";
import { AuthModule } from "../auth/auth.module";
import { ActivityAccessMiddleware } from "./activity-access.middleware";
import { AUTH_ROUTE, OFFICE_ACCESS_ROUTE } from "./const";
import { LoopbackHostMiddleware } from "./loopback-host.middleware";
import { OfficeAccessMiddleware } from "./office-access.middleware";

const ACTIVITY_ROUTE = { path: ACTIVITY_PATH, method: RequestMethod.POST, version: "1" };
const SIGN_IN_ROUTE = { path: AUTH_ROUTE, method: RequestMethod.POST, version: "1" };
const EVERY_ROUTE = { path: OFFICE_ACCESS_ROUTE, method: RequestMethod.ALL };

@Module({
  imports: [AuthModule]
})
export class AccessModule implements NestModule {
  configure(consumer: MiddlewareConsumer) {
    consumer.apply(ActivityAccessMiddleware).forRoutes(ACTIVITY_ROUTE);
    consumer.apply(LoopbackHostMiddleware).exclude(ACTIVITY_ROUTE).forRoutes(EVERY_ROUTE);
    consumer.apply(OfficeAccessMiddleware).exclude(ACTIVITY_ROUTE, SIGN_IN_ROUTE).forRoutes(EVERY_ROUTE);
  }
}
