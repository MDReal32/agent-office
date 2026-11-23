import { Injectable } from "@nestjs/common";

import { LOBBY_ROOM } from "./const";
import { FloorPlanNotReadyException } from "./exceptions/floor-plan-not-ready.exception";
import type { FloorPlan } from "./types/floor-plan";
import type { Occupant } from "./types/occupant";
import type { Seating } from "./types/seating";

@Injectable()
export class FloorPlanService {
  private plan: FloorPlan | null = null;

  furnish(plan: FloorPlan) {
    this.plan = plan;
  }

  current() {
    if (!this.plan) {
      throw new FloorPlanNotReadyException();
    }

    return this.plan;
  }

  /**
   * An agent the roster did not list, such as one a plugin added mid-session, is given a desk in the
   * lobby instead of being dropped, so every agent that works is seen working.
   */
  seat(agentName: string): Seating {
    const plan = this.current();
    const seated = plan.occupants.find(occupant => occupant.id === agentName);
    if (seated) {
      return { occupant: seated, arrived: false };
    }

    const visitor: Occupant = { id: agentName, kind: "agent", roomId: LOBBY_ROOM.id };
    this.plan = { ...plan, occupants: [...plan.occupants, visitor] };

    return { occupant: visitor, arrived: true };
  }
}
