import { join } from "node:path";

import { query } from "@anthropic-ai/claude-agent-sdk";
import { Module } from "@nestjs/common";

import { SuperadminGuard } from "../access/superadmin.guard";
import { ActivityController } from "../activity/activity.controller";
import { ActivityService } from "../activity/activity.service";
import { AuthModule } from "../auth/auth.module";
import { READ_CHECKOUT_STATE } from "../checkout/const";
import { readCheckoutState } from "../checkout/utils/read-checkout-state";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeWorkTracker } from "../events/office-work-tracker.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { FloorPlanLoaderService } from "../floor-plan/floor-plan-loader.service";
import { RUN_PROGRAM } from "../hiring/const";
import { HireDescriberService } from "../hiring/hire-describer.service";
import { HirePullRequestService } from "../hiring/hire-pull-request.service";
import { HireStoreService } from "../hiring/hire-store.service";
import { HiringService } from "../hiring/hiring.service";
import { runProgram } from "../hiring/utils/run-program";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { ChatRecorderService } from "../history/chat-recorder.service";
import { HISTORY_DIRECTORY, OFFICE_HISTORY_DIRECTORY } from "../history/const";
import { OfficeHistoryService } from "../history/office-history.service";
import { PlanLimitsService } from "../limits/plan-limits.service";
import { AgentDrafterService } from "../roster/agent-drafter.service";
import { AgentFilesService } from "../roster/agent-files.service";
import { RUN_DRAFT_QUERY } from "../roster/const";
import { OfficeRoomsService } from "../roster/office-rooms.service";
import { OfficeToolsService } from "../roster/office-tools.service";
import { RosterController } from "../roster/roster.controller";
import type { RunDraftQuery } from "../roster/types/run-draft-query";
import { AgentConversationsService } from "../session/agent-conversations.service";
import { AGENT_ENVIRONMENT, AGENT_SESSION_EXISTS, START_AGENT_SESSION } from "../session/const";
import { OfficeSessionService } from "../session/office-session.service";
import { agentSessionExists } from "../session/utils/agent-session-exists";
import { buildAgentEnvironment } from "../session/utils/build-agent-environment";
import { WriterQueues } from "../session/writer-queues.service";
import { OFFICE_DATA_DIRECTORY, WORKSPACE_ROOT } from "../workspace/const";
import { ChatService } from "./chat.service";
import { FounderDesksService } from "./founder-desks.service";
import { OfficeController } from "./office.controller";

@Module({
  imports: [AuthModule],
  controllers: [OfficeController, ActivityController, RosterController],
  providers: [
    { provide: START_AGENT_SESSION, useValue: query },
    { provide: RUN_DRAFT_QUERY, useValue: query satisfies RunDraftQuery },
    { provide: AGENT_ENVIRONMENT, useFactory: () => buildAgentEnvironment(process.env) },
    { provide: AGENT_SESSION_EXISTS, useValue: agentSessionExists },
    { provide: RUN_PROGRAM, useValue: runProgram },
    {
      provide: READ_CHECKOUT_STATE,
      inject: [WORKSPACE_ROOT],
      useFactory: (workspaceRoot: string) => () => readCheckoutState(workspaceRoot)
    },
    {
      provide: OFFICE_HISTORY_DIRECTORY,
      inject: [OFFICE_DATA_DIRECTORY],
      useFactory: (dataDirectory: string) => join(dataDirectory, HISTORY_DIRECTORY)
    },
    OfficeHistoryService,
    ChatImageStoreService,
    ChatRecorderService,
    FloorPlanService,
    FloorPlanLoaderService,
    OfficeEventBus,
    OfficeWorkTracker,
    WriterQueues,
    OfficeSessionService,
    AgentConversationsService,
    ChatService,
    FounderDesksService,
    PlanLimitsService,
    ActivityService,
    AgentFilesService,
    OfficeRoomsService,
    AgentDrafterService,
    OfficeToolsService,
    HireStoreService,
    HireDescriberService,
    HirePullRequestService,
    HiringService,
    SuperadminGuard
  ]
})
export class OfficeModule {}
