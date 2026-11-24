import { type MiddlewareConsumer, Module, type NestModule, RequestMethod } from "@nestjs/common";

import { ACTIVITY_PATH } from "../activity/const";
import { ActivityAccessMiddleware } from "./activity-access.middleware";
import { AdminPanelAccessService } from "./admin-panel-access.service";
import { OFFICE_ACCESS_ROUTE } from "./const";
import { OfficeAccessMiddleware } from "./office-access.middleware";

const ACTIVITY_ROUTE = { path: ACTIVITY_PATH, method: RequestMethod.POST, version: "1" };

@Module({
  providers: [AdminPanelAccessService]
})
export class AccessModule implements NestModule {
  configure(consumer: MiddlewareConsumer) {
    consumer.apply(ActivityAccessMiddleware).forRoutes(ACTIVITY_ROUTE);
    consumer
      .apply(OfficeAccessMiddleware)
      .exclude(ACTIVITY_ROUTE)
      .forRoutes({ path: OFFICE_ACCESS_ROUTE, method: RequestMethod.ALL });
  }
}
