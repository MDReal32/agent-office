import { join } from "node:path";

import { query } from "@anthropic-ai/claude-agent-sdk";
import { Module } from "@nestjs/common";

import { ActivityController } from "../activity/activity.controller";
import { ActivityService } from "../activity/activity.service";
import { READ_CHECKOUT_STATE } from "../checkout/const";
import { readCheckoutState } from "../checkout/utils/read-checkout-state";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeWorkTracker } from "../events/office-work-tracker.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { ChatRecorderService } from "../history/chat-recorder.service";
import { HISTORY_DIRECTORY, OFFICE_HISTORY_DIRECTORY } from "../history/const";
import { OfficeHistoryService } from "../history/office-history.service";
import { PlanLimitsService } from "../limits/plan-limits.service";
import { AgentConversationsService } from "../session/agent-conversations.service";
import { AGENT_ENVIRONMENT, AGENT_SESSION_EXISTS, START_AGENT_SESSION, WORKSPACE_ROOT } from "../session/const";
import { HrQueue } from "../session/hr-queue";
import { OfficeSessionService } from "../session/office-session.service";
import { agentSessionExists } from "../session/utils/agent-session-exists";
import { buildAgentEnvironment } from "../session/utils/build-agent-environment";
import { findWorkspaceRoot } from "../workspace/find-workspace-root";
import { ChatService } from "./chat.service";
import { FounderDesksService } from "./founder-desks.service";
import { OfficeController } from "./office.controller";

@Module({
  controllers: [OfficeController, ActivityController],
  providers: [
    { provide: START_AGENT_SESSION, useValue: query },
    { provide: WORKSPACE_ROOT, useFactory: () => findWorkspaceRoot(process.cwd()) },
    { provide: AGENT_ENVIRONMENT, useFactory: () => buildAgentEnvironment(process.env) },
    { provide: AGENT_SESSION_EXISTS, useValue: agentSessionExists },
    {
      provide: READ_CHECKOUT_STATE,
      inject: [WORKSPACE_ROOT],
      useFactory: (workspaceRoot: string) => () => readCheckoutState(workspaceRoot)
    },
    {
      provide: OFFICE_HISTORY_DIRECTORY,
      inject: [WORKSPACE_ROOT],
      useFactory: (workspaceRoot: string) => join(workspaceRoot, HISTORY_DIRECTORY)
    },
    OfficeHistoryService,
    ChatImageStoreService,
    ChatRecorderService,
    FloorPlanService,
    OfficeEventBus,
    OfficeWorkTracker,
    HrQueue,
    OfficeSessionService,
    AgentConversationsService,
    ChatService,
    FounderDesksService,
    PlanLimitsService,
    ActivityService
  ]
})
export class OfficeModule {}
