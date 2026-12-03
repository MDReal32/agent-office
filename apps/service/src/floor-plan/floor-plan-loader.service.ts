import { OFFICE_EVENT } from "@agent-office/api";
import { Inject, Injectable, type OnModuleInit } from "@nestjs/common";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { HireStoreService } from "../hiring/hire-store.service";
import { WORKSPACE_ROOT } from "../workspace/const";
import { FloorPlanService } from "./floor-plan.service";
import { loadFloorPlan } from "./utils/load-floor-plan";

/**
 * Reads the floor plan from the workspace when the office starts, and again whenever the office
 * changes the workspace's rooms or agents or hires an agent, showing the new plan on every open page.
 */
@Injectable()
export class FloorPlanLoaderService implements OnModuleInit {
  constructor(
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    private readonly floorPlan: FloorPlanService,
    private readonly events: OfficeEventBus,
    private readonly hires: HireStoreService
  ) {}

  onModuleInit() {
    this.floorPlan.furnish(loadFloorPlan(this.workspaceRoot, this.hires.list()));
  }

  reload() {
    this.floorPlan.refurnish(loadFloorPlan(this.workspaceRoot, this.hires.list()));
    this.events.publish({ type: OFFICE_EVENT.floorPlanChanged, floorPlan: this.floorPlan.current() });
  }
}
