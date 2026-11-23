import { type MiddlewareConsumer, Module, type NestModule, RequestMethod } from "@nestjs/common";

import { AdminPanelAccessService } from "./admin-panel-access.service";
import { OFFICE_ACCESS_ROUTE } from "./const";
import { OfficeAccessMiddleware } from "./office-access.middleware";

@Module({
  providers: [AdminPanelAccessService]
})
export class AccessModule implements NestModule {
  configure(consumer: MiddlewareConsumer) {
    consumer.apply(OfficeAccessMiddleware).forRoutes({ path: OFFICE_ACCESS_ROUTE, method: RequestMethod.ALL });
  }
}
