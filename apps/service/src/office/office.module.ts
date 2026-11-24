import { query } from "@anthropic-ai/claude-agent-sdk";
import { Module } from "@nestjs/common";

import { ActivityController } from "../activity/activity.controller";
import { ActivityService } from "../activity/activity.service";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { AGENT_ENVIRONMENT, START_AGENT_SESSION, WORKSPACE_ROOT } from "../session/const";
import { OfficeSessionService } from "../session/office-session.service";
import { buildAgentEnvironment } from "../session/utils/build-agent-environment";
import { findWorkspaceRoot } from "../workspace/find-workspace-root";
import { OfficeController } from "./office.controller";

@Module({
  controllers: [OfficeController, ActivityController],
  providers: [
    { provide: START_AGENT_SESSION, useValue: query },
    { provide: WORKSPACE_ROOT, useFactory: () => findWorkspaceRoot(process.cwd()) },
    { provide: AGENT_ENVIRONMENT, useFactory: () => buildAgentEnvironment(process.env) },
    FloorPlanService,
    OfficeEventBus,
    OfficeSessionService,
    ActivityService
  ]
})
export class OfficeModule {}
