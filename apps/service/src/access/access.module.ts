import { type MiddlewareConsumer, Module, type NestModule, RequestMethod } from "@nestjs/common";

import { OFFICE_ACCESS_ROUTE } from "./const";
import { OfficeAccessMiddleware } from "./office-access.middleware";

@Module({})
export class AccessModule implements NestModule {
  configure(consumer: MiddlewareConsumer) {
    consumer.apply(OfficeAccessMiddleware).forRoutes({ path: OFFICE_ACCESS_ROUTE, method: RequestMethod.ALL });
  }
}
