import { existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { type AgentChanges, HR_AGENT_ID, type RosterAgent } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { AGENT_FILE_EXTENSION } from "../floor-plan/const";
import { FloorPlanLoaderService } from "../floor-plan/floor-plan-loader.service";
import { OFFICE_CONFIG, WORKSPACE_ROOT } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { RESERVED_AGENT_PREFIXES } from "./const";
import { AgentBuiltInException } from "./exceptions/agent-built-in.exception";
import { AgentExistsException } from "./exceptions/agent-exists.exception";
import { AgentIdReservedException } from "./exceptions/agent-id-reserved.exception";
import { AgentNotFoundException } from "./exceptions/agent-not-found.exception";
import { readAgentFile } from "./utils/read-agent-file";
import { writeAgentFile } from "./utils/write-agent-file";

/**
 * Adds, changes and removes the workspace's agent files, a new one as `<id>.md` in its agents folder,
 * and shows each change on the floor plan at once.
 */
@Injectable()
export class AgentFilesService {
  private readonly agentsDirectory: string;

  constructor(
    @Inject(WORKSPACE_ROOT) workspaceRoot: string,
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "agents" | "coordinator">,
    private readonly floorPlanLoader: FloorPlanLoaderService
  ) {
    this.agentsDirectory = join(workspaceRoot, config.agents);
  }

  list() {
    return this.readAll().map(({ agent }) => agent);
  }

  create(agent: RosterAgent) {
    this.checkNewId(agent.id);
    const path = join(this.agentsDirectory, `${agent.id}${AGENT_FILE_EXTENSION}`);

    mkdirSync(this.agentsDirectory, { recursive: true });
    writeAgentFile(path, agent);
    this.floorPlanLoader.reload();

    return agent;
  }

  /**
   * Refuses an id kept for the office's own desks or the coordinator, or one an agent file has.
   */
  checkNewId(agentId: string) {
    if (
      agentId === this.config.coordinator.agent ||
      RESERVED_AGENT_PREFIXES.some(prefix => agentId.startsWith(prefix))
    ) {
      throw new AgentIdReservedException(agentId);
    }
    const path = join(this.agentsDirectory, `${agentId}${AGENT_FILE_EXTENSION}`);
    if (existsSync(path) || this.readAll().some(file => file.agent.id === agentId)) {
      throw new AgentExistsException(agentId);
    }
  }

  update(agentId: string, changes: AgentChanges) {
    const { path, frontmatter } = this.find(agentId);
    const agent = { ...changes, id: agentId };

    writeAgentFile(path, agent, frontmatter);
    this.floorPlanLoader.reload();

    return agent;
  }

  remove(agentId: string) {
    if (agentId === HR_AGENT_ID) {
      throw new AgentBuiltInException(agentId);
    }

    rmSync(this.find(agentId).path);
    this.floorPlanLoader.reload();
  }

  private find(agentId: string) {
    const file = this.readAll().find(({ agent }) => agent.id === agentId);
    if (!file) {
      throw new AgentNotFoundException(agentId);
    }

    return file;
  }

  private readAll() {
    if (!existsSync(this.agentsDirectory)) {
      return [];
    }

    return readdirSync(this.agentsDirectory, { withFileTypes: true })
      .filter(entry => entry.isFile() && entry.name.endsWith(AGENT_FILE_EXTENSION))
      .map(entry => entry.name)
      .sort()
      .map(fileName => readAgentFile(join(this.agentsDirectory, fileName)));
  }
}
