import { ROSTER_ROUTE, type Roster } from "@agent-office/api";
import {
  Body,
  Controller,
  Delete,
  Get,
  HttpCode,
  HttpStatus,
  Inject,
  Param,
  Post,
  Put,
  UseGuards
} from "@nestjs/common";

import { SuperadminGuard } from "../access/superadmin.guard";
import { AgentHireDto } from "../hiring/dto/agent-hire.dto";
import { HiringService } from "../hiring/hiring.service";
import { OFFICE_CONFIG } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { AgentDrafterService } from "./agent-drafter.service";
import { AgentFilesService } from "./agent-files.service";
import { AgentChangesDto } from "./dto/agent-changes.dto";
import { AgentDraftRequestDto } from "./dto/agent-draft-request.dto";
import { AgentParamsDto } from "./dto/agent-params.dto";
import { RoomParamsDto } from "./dto/room-params.dto";
import { RosterAgentDto } from "./dto/roster-agent.dto";
import { RosterRoomDto } from "./dto/roster-room.dto";
import { OfficeRoomsService } from "./office-rooms.service";

/**
 * The superadmin edits the workspace's rooms and agents from the page.
 */
@Controller({ path: ROSTER_ROUTE, version: "1" })
@UseGuards(SuperadminGuard)
export class RosterController {
  constructor(
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "coordinator">,
    private readonly agents: AgentFilesService,
    private readonly rooms: OfficeRoomsService,
    private readonly drafter: AgentDrafterService,
    private readonly hiring: HiringService
  ) {}

  @Get()
  roster() {
    return {
      rooms: this.rooms.list(),
      agents: this.agents.list(),
      coordinator: this.config.coordinator.agent
    } satisfies Roster;
  }

  @Post("agents")
  createAgent(@Body() agent: RosterAgentDto) {
    return this.agents.create(agent);
  }

  @Post("agent-drafts")
  @HttpCode(HttpStatus.OK)
  draftAgent(@Body() request: AgentDraftRequestDto) {
    return this.drafter.draft(request);
  }

  @Post("hires")
  hireAgent(@Body() draft: AgentHireDto) {
    return this.hiring.hire(draft);
  }

  @Put("agents/:agentId")
  updateAgent(@Param() { agentId }: AgentParamsDto, @Body() changes: AgentChangesDto) {
    return this.agents.update(agentId, changes);
  }

  @Delete("agents/:agentId")
  @HttpCode(HttpStatus.NO_CONTENT)
  removeAgent(@Param() { agentId }: AgentParamsDto) {
    this.agents.remove(agentId);
  }

  @Post("rooms")
  createRoom(@Body() room: RosterRoomDto) {
    return this.rooms.create(room);
  }

  @Put("rooms/:roomId")
  updateRoom(@Param() { roomId }: RoomParamsDto, @Body() room: RosterRoomDto) {
    return this.rooms.update(roomId, room);
  }

  @Delete("rooms/:roomId")
  @HttpCode(HttpStatus.NO_CONTENT)
  removeRoom(@Param() { roomId }: RoomParamsDto) {
    this.rooms.remove(roomId);
  }
}
